// =============================================================================
// HYDRA-UMC-HIL-BRIDGE - tests/serve_process.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The program as a process: how it refuses what it does not know, and how it ends when it is told to.

use std::process::{Command, Stdio};

const BRIDGE: &str = env!("CARGO_BIN_EXE_hydra-umc-hil-bridge");

fn code(args: &[&str]) -> Option<i32> {
    Command::new(BRIDGE)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the binary runs")
        .code()
}

#[test]
fn an_unknown_command_or_option_ends_with_code_2() {
    assert_eq!(code(&[]), Some(0));
    assert_eq!(code(&["--version"]), Some(0));
    assert_eq!(code(&["serv"]), Some(2));
    assert_eq!(code(&["serve", "--require-twin-pas"]), Some(2));
    assert_eq!(code(&["serve", "--urdf", "--sim-robot"]), Some(2));
    assert_eq!(code(&["mirror", "--joint", "a", "--joint", "b"]), Some(2));
    let slow = [
        "route",
        "--mode",
        "real",
        "--joint",
        "j",
        "--position",
        "1",
        "--clear-distance",
        "2",
        "--transport-latency-ms",
        "soon",
    ];
    assert_eq!(code(&slow), Some(2));
}

#[cfg(unix)]
#[test]
fn sigterm_ends_a_serving_bridge_with_code_0() {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::{Duration, Instant};

    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
        .to_string();
    let mut child = Command::new(BRIDGE)
        .args([
            "serve",
            "--addr",
            "127.0.0.1",
            "--port",
            &port,
            "--health-open",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    let mut answer = String::new();
    while Instant::now() < end && !answer.contains("200") {
        if let Ok(mut stream) = TcpStream::connect(format!("127.0.0.1:{port}")) {
            let _ = stream
                .write_all(b"GET /health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
            answer.clear();
            let _ = stream.read_to_string(&mut answer);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert!(answer.contains("200"), "the bridge never answered");
    let killed = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            // killed by the signal there would be no code: it left by itself
            assert_eq!(status.code(), Some(0));
            break;
        }
        if Instant::now() > end {
            let _ = child.kill();
            panic!("the bridge did not end after SIGTERM");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
