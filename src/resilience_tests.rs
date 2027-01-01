// =============================================================================
// HYDRA-UMC-HIL-BRIDGE - src/resilience_tests.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A slow client must not silence the watchdog; a stop is repeated until it arrives; an order without an answer is watched; the
//! checks read the order the way it is delivered; nothing is claimed to have moved when there is no controller.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::bridge::TransportError;
use crate::safety_zones::{ZonesState, ZonesVerdict};
use crate::server::{bind, run_with_config, InterlockConfig, ServerConfig};
use crate::twin_link::{RecordingStateSink, TwinSimSink};
use crate::watchdog::WatchdogConfig;

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
}

/// A twin that keeps what it was sent. `answer` gives the status for the n-th request with that body; None closes without a word.
fn fake_twin(
    answer: impl Fn(usize, &str) -> Option<u16> + Send + 'static,
) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let log = seen.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut raw = Vec::new();
            let mut chunk = [0u8; 512];
            let body = loop {
                let Ok(n) = stream.read(&mut chunk) else {
                    break String::new();
                };
                raw.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&raw).to_string();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length: usize = head
                        .lines()
                        .find_map(|l| l.strip_prefix("Content-Length: "))
                        .and_then(|l| l.parse().ok())
                        .unwrap_or(0);
                    if body.len() >= length {
                        break body.to_string();
                    }
                }
                if n == 0 {
                    break String::new();
                }
            };
            let nth = {
                let mut log = log.lock().unwrap();
                log.push(body.clone());
                log.iter().filter(|b| **b == body).count()
            };
            if let Some(status) = answer(nth, &body) {
                let _ = stream.write_all(
                    format!("HTTP/1.1 {status} X\r\nContent-Length: 0\r\n\r\n").as_bytes(),
                );
            }
        }
    });
    (addr, seen)
}

fn config(sim: Option<String>) -> ServerConfig {
    ServerConfig {
        interlock: InterlockConfig {
            allow_unsigned_risk: true,
            ..InterlockConfig::default()
        },
        watchdog: WatchdogConfig {
            require_validity: true,
            ..WatchdogConfig::default()
        },
        sim_robot: sim.map(|addr| {
            Arc::new(TwinSimSink {
                addr,
                token: "t".repeat(16),
                timeout: Duration::from_millis(500),
            })
        }),
        ..ServerConfig::default()
    }
}

fn start(config: ServerConfig) -> u16 {
    let server = bind("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    std::thread::spawn(move || run_with_config(server, config));
    port
}

fn ask(port: u16, method: &str, path: &str, body: &str) -> (u16, String, String) {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(4)))
        .unwrap();
    let request = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(request.as_bytes()).unwrap();
    let mut raw = String::new();
    if stream.read_to_string(&mut raw).is_err() && raw.is_empty() {
        return (0, String::new(), String::new());
    }
    let (head, body) = raw.split_once("\r\n\r\n").unwrap_or((raw.as_str(), ""));
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    (status, head.to_string(), body.to_string())
}

fn order(valid_for_ms: u64) -> String {
    format!(
        r#"{{"mode":"real","joint":"j1","position":0.5,"risk":{{"collision_imminent":false,"distance_m":1.0}},"issued_at_ms":{},"valid_for_ms":{valid_for_ms}}}"#,
        now()
    )
}

fn stops(seen: &Mutex<Vec<String>>) -> usize {
    seen.lock()
        .unwrap()
        .iter()
        .filter(|b| b.contains("\"stop\""))
        .count()
}

fn wait_for(what: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(3);
    while Instant::now() < end {
        if what() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn clients_that_never_send_their_body_leave_the_watchdog_and_the_service_running() {
    let (addr, seen) = fake_twin(|_, _| Some(200));
    let port = start(config(Some(addr)));
    assert_eq!(ask(port, "POST", "/route", &order(800)).0, 200);
    // one after another: the HTTP library gives each connection its own thread only when it arrives alone
    let stalled: Vec<TcpStream> = (0..12)
        .map(|_| {
            let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
            stream
                .write_all(b"POST /route HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: 2000\r\n\r\n")
                .unwrap();
            std::thread::sleep(Duration::from_millis(20));
            stream
        })
        .collect();
    assert!(wait_for(|| stops(&seen) >= 1), "the joint was not stopped");
    assert_eq!(ask(port, "GET", "/stats", "").0, 200);
    drop(stalled);
}

/// A twin that takes an order at once and never answers a stop, each connection on its own; it keeps when each stop arrived.
fn twin_silent_on_stops() -> (String, Arc<Mutex<Vec<Instant>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    let arrived = Arc::new(Mutex::new(Vec::new()));
    let log = arrived.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let log = log.clone();
            std::thread::spawn(move || {
                let mut raw = Vec::new();
                let mut chunk = [0u8; 512];
                loop {
                    let Ok(n) = stream.read(&mut chunk) else {
                        return;
                    };
                    raw.extend_from_slice(&chunk[..n]);
                    if n == 0 || raw.ends_with(b"}") {
                        break;
                    }
                }
                if String::from_utf8_lossy(&raw).contains("\"stop\"") {
                    log.lock().unwrap().push(Instant::now());
                    std::thread::sleep(Duration::from_secs(2));
                } else {
                    let _ = stream.write_all(b"HTTP/1.1 200 X\r\nContent-Length: 0\r\n\r\n");
                }
            });
        }
    });
    (addr, arrived)
}

#[test]
fn the_stop_of_one_joint_does_not_wait_for_the_answer_about_another() {
    let (addr, arrived) = twin_silent_on_stops();
    let port = start(config(Some(addr)));
    let first = order(600);
    for joint in ["j1", "j2", "j3"] {
        let body = first.replace("\"j1\"", &format!("\"{joint}\""));
        assert_eq!(ask(port, "POST", "/route", &body).0, 200);
    }
    assert!(wait_for(|| arrived.lock().unwrap().len() >= 3));
    let arrived = arrived.lock().unwrap();
    let spread = arrived[2].duration_since(arrived[0]);
    assert!(
        spread < Duration::from_millis(350),
        "the stops went one after another: {spread:?}"
    );
}

#[test]
fn a_stop_that_did_not_arrive_is_sent_again() {
    let (addr, seen) = fake_twin(|nth, body| {
        Some(if body.contains("\"stop\"") && nth == 1 {
            500
        } else {
            200
        })
    });
    let port = start(config(Some(addr)));
    assert_eq!(ask(port, "POST", "/route", &order(100)).0, 200);
    assert!(wait_for(|| stops(&seen) >= 2), "the stop was not repeated");
    assert!(wait_for(|| {
        let stats = ask(port, "GET", "/stats", "").2;
        stats.contains("\"watchdogStops\":1")
            && stats.contains("\"watchdogStopFailures\":1")
            && stats.contains("\"watchdogStopPending\":[]")
    }));
}

#[test]
fn an_order_that_got_no_answer_is_watched_and_stopped() {
    let (addr, seen) = fake_twin(|_, body| body.contains("\"stop\"").then_some(200));
    let port = start(config(Some(addr)));
    let (status, _, body) = ask(port, "POST", "/route", &order(300));
    assert_eq!(status, 200);
    assert!(body.contains("may have arrived"), "{body}");
    assert!(wait_for(|| stops(&seen) >= 1), "nothing stopped the joint");
}

#[derive(Debug)]
struct Danger;

impl ZonesState for Danger {
    fn state(&self) -> Result<ZonesVerdict, TransportError> {
        Ok(ZonesVerdict {
            state: "DANGER".to_string(),
            at_ms: Some(now()),
        })
    }
}

#[test]
fn however_the_order_is_written_the_zones_are_asked() {
    let (addr, seen) = fake_twin(|_, _| Some(200));
    let port = start(ServerConfig {
        safety_zones: Some(Arc::new(Danger)),
        ..config(Some(addr))
    });
    let at = now();
    let object = order(400).replace("\"mode\":\"real\"", "\"mode\":{\"real\":null}");
    let list = format!(
        r#"["real","j1",0.5,{{"collision_imminent":false,"distance_m":1.0}},null,null,null,{{}},{at},400,null]"#
    );
    for body in [order(400), object, list] {
        let status = ask(port, "POST", "/route", &body).0;
        assert!(status == 409 || status == 400, "{status} for {body}");
    }
    assert!(seen.lock().unwrap().is_empty(), "an order went through");
}

#[test]
fn without_a_controller_nothing_is_said_to_have_moved() {
    let twin = Arc::new(RecordingStateSink::connected());
    let port = start(ServerConfig {
        twin: Some(twin.clone()),
        twin_only_moved: true,
        ..config(None)
    });
    let (status, head, _) = ask(port, "POST", "/route", &order(400));
    assert_eq!(status, 200);
    assert!(head.contains("X-Warning: no controller"), "{head}");
    assert!(
        head.contains("X-Twin-Report: not_sent_no_controller"),
        "{head}"
    );
    assert!(twin.received.lock().unwrap().is_empty());
}

#[test]
fn a_bridge_told_to_end_stops_the_joints_that_hold_an_order() {
    let (addr, seen) = fake_twin(|_, _| Some(200));
    let stop = Arc::new(AtomicBool::new(false));
    let server = bind("127.0.0.1:0").unwrap();
    let port = server.server_addr().to_ip().unwrap().port();
    let config = ServerConfig {
        stop: stop.clone(),
        ..config(Some(addr))
    };
    let serving = std::thread::spawn(move || run_with_config(server, config));
    assert_eq!(ask(port, "POST", "/route", &order(1000)).0, 200);
    assert_eq!(stops(&seen), 0);
    stop.store(true, Ordering::SeqCst);
    serving.join().unwrap();
    assert_eq!(stops(&seen), 1);
}

#[test]
fn an_option_that_is_not_known_repeated_or_empty_is_refused() {
    let check = |list: &[&str]| {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        let (valued, switches) = crate::options_of("serve").unwrap();
        crate::check_options(&args, valued, switches)
    };
    assert!(check(&["--port", "1", "--sim-robot"]).is_ok());
    for bad in [
        &["--require-twin-pas"][..],
        &["--safety-zone-url", "http://x"],
        &["--urdf", "--sim-robot"],
        &["--urdf"],
        &["--replay", "--replay"],
    ] {
        assert!(check(bad).is_err(), "{bad:?}");
    }
}
