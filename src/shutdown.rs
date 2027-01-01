// =============================================================================
// HYDRA-UMC-HIL-BRIDGE - src/shutdown.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! SIGTERM and SIGINT: the server is asked to stop its joints before the process ends.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[cfg(unix)]
static REQUESTED: AtomicBool = AtomicBool::new(false);

#[cfg(unix)]
extern "C" fn note(_signal: i32) {
    // storing an atomic is one of the few things a signal handler may do
    REQUESTED.store(true, Ordering::SeqCst);
}

/// Sets `stop` once the process is told to end. Elsewhere than unix nothing is installed.
#[cfg(unix)]
pub fn on_terminate(stop: Arc<AtomicBool>) {
    extern "C" {
        fn signal(signum: i32, handler: extern "C" fn(i32)) -> usize;
    }
    const SIGINT: i32 = 2;
    const SIGTERM: i32 = 15;
    // SAFETY: `signal` is the C library's, the handler only stores an atomic.
    unsafe {
        signal(SIGINT, note);
        signal(SIGTERM, note);
    }
    std::thread::spawn(move || {
        while !REQUESTED.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        stop.store(true, Ordering::SeqCst);
    });
}

#[cfg(not(unix))]
pub fn on_terminate(_stop: Arc<AtomicBool>) {}
