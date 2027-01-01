// =============================================================================
// HYDRA-UMC-HIL-BRIDGE - src/bridge.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Real bidirectional routing: which sink a `JointCommand` actually
//! reaches, and whether the safety interlock (`interlock.rs`) blocks it
//! first. `CommandSink` is a trait rather than a concrete gRPC/WebSocket
//! client because neither transport is wired in yet (see `Cargo.toml`) -
//! `RecordingSink` is the one always-succeeds implementation, and
//! `SimulatedTransport` is a second implementation that can model a slow
//! or disconnected link (configurable latency/timeout/connection state)
//! so the bridge's fail-safe behavior is testable without any real
//! hardware or transport. Both are honest about not transmitting
//! anywhere real: the same reasoning as `NullEStopRequester` in
//! HYDRA-UMC-SAFETY-ZONES.

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use crate::interlock::{assess_optional_interlock, InterlockDecision, TwinRiskReport};
use crate::protocol::{JointCommand, Mode};

/// A transport-level failure to deliver a command - distinct from an
/// `InterlockDecision::Block` (a deliberate safety refusal). Either one
/// must stop the bridge from claiming the command reached real hardware.
#[derive(Debug, Clone, PartialEq)]
pub enum TransportError {
    /// The send did not complete within the transport's own timeout.
    Timeout { after_ms: u64 },
    /// The transport has no live connection to send on at all.
    Disconnected,
    /// The other end answered and refused (an HTTP status that is not a success).
    Rejected { status: u16 },
    /// The order left this machine and no answer came back: it may have arrived.
    Unconfirmed,
}

impl fmt::Display for TransportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TransportError::Timeout { after_ms } => {
                write!(f, "transport timed out after {after_ms}ms")
            }
            TransportError::Disconnected => write!(f, "transport is disconnected"),
            TransportError::Unconfirmed => {
                write!(f, "sent, but no answer came back: it may have arrived")
            }
            TransportError::Rejected { status } => {
                write!(f, "the other end refused it with status {status}")
            }
        }
    }
}

pub trait CommandSink {
    fn send(&mut self, command: &JointCommand) -> Result<(), TransportError>;

    /// What is on the other side, as the answer and the audit name it. No sink of this bridge reaches a real robot yet.
    fn name(&self) -> &'static str {
        "recording"
    }

    /// Stops a joint: asked by the watchdog when the lease of the last command ran out. A sink that cannot stop reports it, because a
    /// stop that did not happen must not be taken for one that did.
    fn stop(&mut self, _joint: &str) -> Result<(), TransportError> {
        Err(TransportError::Disconnected)
    }
}

#[derive(Debug, Default)]
pub struct RecordingSink {
    pub received: Vec<JointCommand>,
    pub stopped: Vec<String>,
}

impl CommandSink for RecordingSink {
    fn send(&mut self, command: &JointCommand) -> Result<(), TransportError> {
        self.received.push(command.clone());
        Ok(())
    }

    fn stop(&mut self, joint: &str) -> Result<(), TransportError> {
        self.stopped.push(joint.to_string());
        Ok(())
    }
}

/// A clock that only moves when a test or a scenario moves it, so a simulated link can
/// depend on time without waiting for it. Clones share the same time.
#[derive(Debug, Clone, Default)]
pub struct SimClock {
    now_ms: Arc<AtomicU64>,
}

impl SimClock {
    // Only the scenarios of the tests make a clock; the service binary never calls this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn new() -> Self {
        SimClock::default()
    }

    pub fn now_ms(&self) -> u64 {
        self.now_ms.load(Ordering::SeqCst)
    }

    // Only the scenarios of the tests move a clock by hand; the service binary never calls this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn advance(&self, ms: u64) {
        let now = self.now_ms.load(Ordering::SeqCst);
        self.now_ms.store(now.saturating_add(ms), Ordering::SeqCst);
    }
}

/// A transport stand-in that can simulate the two ways a real link fails
/// without needing real hardware to provoke them: a connection that
/// isn't there (`connected = false`) and a link that is too slow
/// (`latency_ms > timeout_ms`). Successful sends are still recorded, so
/// tests can assert on what actually got through.
#[derive(Debug)]
pub struct SimulatedTransport {
    pub connected: bool,
    pub latency_ms: u64,
    pub timeout_ms: u64,
    pub received: Vec<JointCommand>,
    /// The clock of the scenario, when there is one (see `with_clock`). Without it the
    /// transport does not look at time at all, as before.
    pub clock: Option<SimClock>,
    /// Intervals `[from_ms, to_ms)` of the clock during which the link is down.
    pub down_windows: Vec<(u64, u64)>,
    /// For every delivered command, when it arrived: the clock plus the latency.
    pub arrivals_ms: Vec<u64>,
}

impl SimulatedTransport {
    /// A transport with no artificial latency or timeout - every send
    /// that reaches it succeeds. Verifiable timeouts are opted into via
    /// `with_timeout`.
    pub fn healthy() -> Self {
        SimulatedTransport {
            connected: true,
            latency_ms: 0,
            timeout_ms: u64::MAX,
            received: Vec::new(),
            clock: None,
            down_windows: Vec::new(),
            arrivals_ms: Vec::new(),
        }
    }

    pub fn with_timeout(mut self, latency_ms: u64, timeout_ms: u64) -> Self {
        self.latency_ms = latency_ms;
        self.timeout_ms = timeout_ms;
        self
    }

    /// Gives the transport a clock the scenario moves by hand.
    // Only the scenarios of the tests move a clock by hand; the service binary never calls this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_clock(mut self, clock: SimClock) -> Self {
        self.clock = Some(clock);
        self
    }

    /// The link is down from `from_ms` up to, not including, `to_ms` of the clock.
    /// It only has an effect together with `with_clock`.
    // Only the scenarios of the tests move a clock by hand; the service binary never calls this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn with_down_window(mut self, from_ms: u64, to_ms: u64) -> Self {
        self.down_windows.push((from_ms, to_ms));
        self
    }

    pub fn disconnected() -> Self {
        SimulatedTransport {
            connected: false,
            latency_ms: 0,
            timeout_ms: u64::MAX,
            received: Vec::new(),
            clock: None,
            down_windows: Vec::new(),
            arrivals_ms: Vec::new(),
        }
    }
}

impl CommandSink for SimulatedTransport {
    fn name(&self) -> &'static str {
        "simulated_transport"
    }

    fn send(&mut self, command: &JointCommand) -> Result<(), TransportError> {
        if !self.connected {
            return Err(TransportError::Disconnected);
        }
        if let Some(clock) = &self.clock {
            let now = clock.now_ms();
            if self
                .down_windows
                .iter()
                .any(|(from, to)| now >= *from && now < *to)
            {
                return Err(TransportError::Disconnected);
            }
        }
        if self.latency_ms > self.timeout_ms {
            return Err(TransportError::Timeout {
                after_ms: self.timeout_ms,
            });
        }
        if let Some(clock) = &self.clock {
            self.arrivals_ms
                .push(clock.now_ms().saturating_add(self.latency_ms));
        }
        self.received.push(command.clone());
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum RouteOutcome {
    SentReal,
    SentSimulation,
    BlockedByInterlock {
        reason: String,
    },
    /// The interlock allowed the command (or simulation mode never gates
    /// it), but the transport itself failed to deliver it - fail-safe:
    /// this is never reported as `SentReal`/`SentSimulation`, so a caller
    /// can never mistake a dropped command for a delivered one.
    TransportFailure {
        reason: String,
    },
}

impl RouteOutcome {
    /// A stable, machine-readable name for what happened - the same three
    /// things a caller must never confuse: a command that was only
    /// simulated, one that was blocked on purpose, and one that failed to
    /// be delivered.
    pub fn kind(&self) -> &'static str {
        match self {
            RouteOutcome::SentReal => "sent_real",
            RouteOutcome::SentSimulation => "sent_simulation",
            RouteOutcome::BlockedByInterlock { .. } => "blocked_by_interlock",
            RouteOutcome::TransportFailure { .. } => "transport_failure",
        }
    }

    /// True only when a transport really accepted the command. A simulated
    /// send reached the twin, not the machine, so it is `true` here and
    /// `kind()` is what says which one it was.
    pub fn delivered(&self) -> bool {
        matches!(self, RouteOutcome::SentReal | RouteOutcome::SentSimulation)
    }

    /// One operational log line: mode, kind, delivery and the reason if any.
    pub fn log_line(&self, mode: Mode) -> String {
        let reason = match self {
            RouteOutcome::BlockedByInterlock { reason }
            | RouteOutcome::TransportFailure { reason } => {
                format!(" reason={reason:?}")
            }
            _ => String::new(),
        };
        format!(
            "[hil-bridge] route mode={:?} kind={} delivered={}{}",
            mode,
            self.kind(),
            self.delivered(),
            reason
        )
    }
}

pub struct Bridge {
    pub mode: Mode,
}

impl Bridge {
    pub fn new(mode: Mode) -> Self {
        Bridge { mode }
    }

    /// Routes one command according to the bridge's current mode. A
    /// `Real`-mode command is only forwarded to `real_sink` if the
    /// interlock allows it; a `risk` of `None` BLOCKS it (fail closed: no twin report
    /// is not the same as no risk, and omitting the report must never be enough to
    /// reach the hardware).
    /// `Simulation`-mode commands always reach `sim_sink`, ungated - see
    /// `protocol::Mode::Simulation`'s own docs for why.
    pub fn route_command(
        &self,
        command: JointCommand,
        risk: Option<TwinRiskReport>,
        real_sink: &mut dyn CommandSink,
        sim_sink: &mut dyn CommandSink,
    ) -> RouteOutcome {
        match self.mode {
            Mode::Simulation => match sim_sink.send(&command) {
                Ok(()) => RouteOutcome::SentSimulation,
                Err(e) => RouteOutcome::TransportFailure {
                    reason: e.to_string(),
                },
            },
            Mode::Real => match assess_optional_interlock(risk.as_ref()) {
                InterlockDecision::Allow => match real_sink.send(&command) {
                    Ok(()) => RouteOutcome::SentReal,
                    Err(e) => RouteOutcome::TransportFailure {
                        reason: e.to_string(),
                    },
                },
                InterlockDecision::Block { reason } => RouteOutcome::BlockedByInterlock { reason },
            },
        }
    }

    /// Real-vs-virtual shadowing: mirrors a command onto `mirror_sink`
    /// unconditionally, independent of `self.mode` and never gated by the
    /// interlock - shadowing a real robot's motion into the twin (or a
    /// simulated one back out) is observation, not actuation. Still
    /// reports a transport failure rather than swallowing it, so a
    /// dropped shadow update is never silently mistaken for a delivered
    /// one.
    pub fn mirror_command(
        &self,
        command: &JointCommand,
        mirror_sink: &mut dyn CommandSink,
    ) -> Result<(), TransportError> {
        mirror_sink.send(command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear() -> TwinRiskReport {
        TwinRiskReport {
            collision_imminent: false,
            distance_m: 2.0,
        }
    }

    fn cmd(joint: &str, position: f64) -> JointCommand {
        JointCommand {
            joint: joint.to_string(),
            position,
        }
    }

    #[test]
    fn the_three_easily_confused_outcomes_have_distinct_kinds() {
        let sim = RouteOutcome::SentSimulation;
        let blocked = RouteOutcome::BlockedByInterlock { reason: "x".into() };
        let failed = RouteOutcome::TransportFailure { reason: "y".into() };
        assert_eq!(sim.kind(), "sent_simulation");
        assert_eq!(blocked.kind(), "blocked_by_interlock");
        assert_eq!(failed.kind(), "transport_failure");
        assert!(sim.delivered());
        assert!(!blocked.delivered());
        assert!(!failed.delivered());
        assert_eq!(RouteOutcome::SentReal.kind(), "sent_real");
    }

    #[test]
    fn the_log_line_names_mode_kind_delivery_and_reason() {
        let line = RouteOutcome::BlockedByInterlock {
            reason: "collision".into(),
        }
        .log_line(Mode::Real);
        assert!(line.contains("mode=Real"));
        assert!(line.contains("kind=blocked_by_interlock"));
        assert!(line.contains("delivered=false"));
        assert!(line.contains("collision"));
        assert!(!RouteOutcome::SentSimulation
            .log_line(Mode::Simulation)
            .contains("reason="));
    }

    #[test]
    fn simulation_mode_always_routes_to_sim_sink() {
        let bridge = Bridge::new(Mode::Simulation);
        let mut real = RecordingSink::default();
        let mut sim = RecordingSink::default();
        let risk = Some(TwinRiskReport {
            collision_imminent: true,
            distance_m: 0.0,
        });
        let outcome = bridge.route_command(cmd("j1", 0.5), risk, &mut real, &mut sim);
        assert_eq!(outcome, RouteOutcome::SentSimulation);
        assert_eq!(sim.received.len(), 1);
        assert!(real.received.is_empty());
    }

    #[test]
    fn real_mode_routes_to_real_sink_when_the_twin_reports_it_clear() {
        let bridge = Bridge::new(Mode::Real);
        let mut real = RecordingSink::default();
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), Some(clear()), &mut real, &mut sim);
        assert_eq!(outcome, RouteOutcome::SentReal);
        assert_eq!(real.received.len(), 1);
        assert!(sim.received.is_empty());
    }

    #[test]
    fn real_mode_without_a_twin_report_is_blocked_and_never_reaches_the_hardware() {
        let bridge = Bridge::new(Mode::Real);
        let mut real = RecordingSink::default();
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), None, &mut real, &mut sim);
        match outcome {
            RouteOutcome::BlockedByInterlock { reason } => {
                assert!(reason.contains("no twin risk report"))
            }
            other => panic!("expected a block, got {other:?}"),
        }
        assert!(real.received.is_empty());
    }

    #[test]
    fn simulation_mode_does_not_need_a_twin_report() {
        let bridge = Bridge::new(Mode::Simulation);
        let mut real = RecordingSink::default();
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), None, &mut real, &mut sim);
        assert_eq!(outcome, RouteOutcome::SentSimulation);
    }

    #[test]
    fn real_mode_blocked_by_interlock_never_reaches_real_sink() {
        let bridge = Bridge::new(Mode::Real);
        let mut real = RecordingSink::default();
        let mut sim = RecordingSink::default();
        let risk = Some(TwinRiskReport {
            collision_imminent: true,
            distance_m: 0.01,
        });
        let outcome = bridge.route_command(cmd("j1", 0.5), risk, &mut real, &mut sim);
        assert!(matches!(outcome, RouteOutcome::BlockedByInterlock { .. }));
        assert!(real.received.is_empty());
    }

    #[test]
    fn mirror_reaches_sink_regardless_of_mode() {
        let bridge = Bridge::new(Mode::Real);
        let mut mirror = RecordingSink::default();
        let result = bridge.mirror_command(&cmd("j1", 1.0), &mut mirror);
        assert_eq!(result, Ok(()));
        assert_eq!(mirror.received.len(), 1);
    }

    #[test]
    fn simulated_transport_healthy_delivers_the_command() {
        let mut transport = SimulatedTransport::healthy();
        let result = transport.send(&cmd("j1", 0.5));
        assert_eq!(result, Ok(()));
        assert_eq!(transport.received.len(), 1);
    }

    #[test]
    fn simulated_transport_disconnected_fails_safe_without_hardware() {
        let mut transport = SimulatedTransport::disconnected();
        let result = transport.send(&cmd("j1", 0.5));
        assert_eq!(result, Err(TransportError::Disconnected));
        assert!(transport.received.is_empty());
    }

    #[test]
    fn simulated_transport_verifiable_timeout_when_latency_exceeds_budget() {
        let mut transport = SimulatedTransport::healthy().with_timeout(150, 100);
        let result = transport.send(&cmd("j1", 0.5));
        assert_eq!(result, Err(TransportError::Timeout { after_ms: 100 }));
        assert!(transport.received.is_empty());
    }

    #[test]
    fn simulated_transport_latency_at_exactly_the_timeout_still_succeeds() {
        // Boundary: latency == timeout counts as still within budget, not over it.
        let mut transport = SimulatedTransport::healthy().with_timeout(100, 100);
        let result = transport.send(&cmd("j1", 0.5));
        assert_eq!(result, Ok(()));
        assert_eq!(transport.received.len(), 1);
    }

    #[test]
    fn simulated_transport_preserves_confirmed_command_order() {
        // This is evidence for the local transport contract only: commands
        // confirmed by one sink retain their issuance order. A real network
        // transport must provide its own sequence/acknowledgement guarantee
        // before it can claim this property across a connection.
        let mut transport = SimulatedTransport::healthy();
        transport.send(&cmd("j1", 0.1)).unwrap();
        transport.send(&cmd("j2", 0.2)).unwrap();
        assert_eq!(transport.received, vec![cmd("j1", 0.1), cmd("j2", 0.2)]);
    }

    #[test]
    fn real_mode_transport_timeout_never_reports_sent_real() {
        // The safe-failure path this vital improvement closes: interlock
        // allows the command (no risk reported), but the transport itself
        // times out - the bridge must not claim delivery happened.
        let bridge = Bridge::new(Mode::Real);
        let mut real = SimulatedTransport::healthy().with_timeout(500, 100);
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), Some(clear()), &mut real, &mut sim);
        assert_eq!(
            outcome,
            RouteOutcome::TransportFailure {
                reason: "transport timed out after 100ms".to_string()
            }
        );
        assert!(real.received.is_empty());
    }

    #[test]
    fn real_mode_disconnected_transport_never_reports_sent_real() {
        let bridge = Bridge::new(Mode::Real);
        let mut real = SimulatedTransport::disconnected();
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), Some(clear()), &mut real, &mut sim);
        assert_eq!(
            outcome,
            RouteOutcome::TransportFailure {
                reason: "transport is disconnected".to_string()
            }
        );
    }

    #[test]
    fn interlock_block_takes_precedence_over_transport_state() {
        // Even a perfectly healthy transport must not be used once the
        // interlock has already decided to block - the interlock check
        // runs first and short-circuits.
        let bridge = Bridge::new(Mode::Real);
        let mut real = SimulatedTransport::healthy();
        let mut sim = RecordingSink::default();
        let risk = Some(TwinRiskReport {
            collision_imminent: true,
            distance_m: 0.01,
        });
        let outcome = bridge.route_command(cmd("j1", 0.5), risk, &mut real, &mut sim);
        assert!(matches!(outcome, RouteOutcome::BlockedByInterlock { .. }));
        assert!(real.received.is_empty());
    }

    #[test]
    fn a_transport_without_a_clock_ignores_down_windows_and_keeps_no_arrivals() {
        let mut transport = SimulatedTransport::healthy().with_down_window(0, 1_000);
        assert_eq!(transport.send(&cmd("j1", 0.5)), Ok(()));
        assert!(transport.arrivals_ms.is_empty());
    }

    #[test]
    fn a_delivered_command_is_stamped_with_the_clock_plus_the_latency() {
        let clock = SimClock::new();
        let mut transport = SimulatedTransport::healthy()
            .with_timeout(30, 100)
            .with_clock(clock.clone());
        clock.advance(500);
        transport.send(&cmd("j1", 0.1)).unwrap();
        clock.advance(250);
        transport.send(&cmd("j1", 0.2)).unwrap();
        assert_eq!(transport.arrivals_ms, vec![530, 780]);
    }

    #[test]
    fn the_link_is_down_inside_the_window_and_back_at_its_end() {
        let clock = SimClock::new();
        let mut transport = SimulatedTransport::healthy()
            .with_clock(clock.clone())
            .with_down_window(100, 200);
        assert_eq!(transport.send(&cmd("j1", 0.1)), Ok(()));
        clock.advance(100);
        assert_eq!(
            transport.send(&cmd("j1", 0.2)),
            Err(TransportError::Disconnected)
        );
        clock.advance(99);
        assert_eq!(
            transport.send(&cmd("j1", 0.3)),
            Err(TransportError::Disconnected)
        );
        clock.advance(1);
        assert_eq!(transport.send(&cmd("j1", 0.4)), Ok(()));
        assert_eq!(transport.received.len(), 2);
    }

    #[test]
    fn a_real_mode_command_in_a_down_window_is_a_transport_failure_never_sent_real() {
        let clock = SimClock::new();
        let bridge = Bridge::new(Mode::Real);
        let mut real = SimulatedTransport::healthy()
            .with_clock(clock.clone())
            .with_down_window(0, 50);
        let mut sim = RecordingSink::default();
        let outcome = bridge.route_command(cmd("j1", 0.5), Some(clear()), &mut real, &mut sim);
        assert!(matches!(outcome, RouteOutcome::TransportFailure { .. }));
        clock.advance(50);
        let outcome = bridge.route_command(cmd("j1", 0.5), Some(clear()), &mut real, &mut sim);
        assert_eq!(outcome, RouteOutcome::SentReal);
    }

    #[test]
    fn clones_of_a_clock_share_the_same_time() {
        let clock = SimClock::new();
        let other = clock.clone();
        clock.advance(7);
        assert_eq!(other.now_ms(), 7);
        other.advance(u64::MAX);
        assert_eq!(clock.now_ms(), u64::MAX);
    }
}
