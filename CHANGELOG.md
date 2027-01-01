# Changelog

All notable changes to this project are documented here.

## [Unreleased]

- The signed context of a twin verdict (model, physics, zones and collision settings) is checked; `--twin-require-context` (off by default) refuses a verdict without it or without a collision check.
- The watchdog has its own thread and a stalled request body holds no worker, so slow clients cannot silence either.
- A stop that does not arrive is sent again; stops never wait behind an order; `/stats` lists the pending ones.
- An order that got no answer is watched and stopped; `SIGTERM` stops the joints before the process ends.
- The zones and the enforced shadow read the order with the same reader that delivers it.
- Without a controller a real order says it was only recorded, and the twin is not told a position.
- An unknown command or an unknown, repeated or valueless option ends with code 2.
- The service unit opens `GET /health`, the health path of the manifest.
- Documentation: examples that give the result they show, and what the token protects.

- READMEs: the build section states the current number of Rust tests (289).

### Changed

- A regression test checks that the stop of one joint does not wait for the answer about another.
- The README files in the eight languages state the current number of automated tests, 299.

### Fixed

- `protocol.rs`: the `Mode` type is declared above the test module, so the lint step of CI passes again.

### Added

- A screenshot in the README, in the eight languages, from a real run with made-up sample data.

- READMEs: the safety note says which real machines motion commands have moved (a 3D printer and a pick and place machine, not a CNC or a laser).

## [0.2.1] - More command tests and current project tools

### Changed

- The lock of the shared tools records the current text of `tools/status_lights.py` and `tools/universal_readme_check.py`.
- The name and e-mail of the author are now in the file headers.

- **The shared project tool is refreshed:** `doctor` counts a CHANGELOG note written right under the version heading, and the ecosystem release check reports a clear problem when `repositories` is not a list.
- **The README is regenerated from its source:** the iOS app is listed as SwiftUI in the related repositories, in the eight languages.

- **The coverage report names the lines no test reaches:** the `Coverage` workflow passes `--show-missing-lines`, so its log lists the uncovered lines of every file.

- **Tests of the `route`, `mirror` and `compare-dynamics` commands and a higher coverage floor:** the exit status of `route` is tested for every refused input and for each decision of the bridge (sent in simulation, blocked with no report, an imminent collision or a clear way, a transport that is cut or too slow), `mirror` for a good and a bad command, and `compare-dynamics` for its refusals; a simulator that cannot be started, that refuses or that prints no JSON is named. The floor of the line coverage goes from 92 to 95.

## [0.2.0] - Hardening and fixes

- **The shared tool lock no longer names the removed workflow:** `tools/shared_tools.lock.json` drops `dashboard-dispatch.yml`, which is not part of the repository any more.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

- **A web page can no longer use this service through the browser of its own machine:** with no token configured, a page opened on the same computer could point its domain at 127.0.0.1 (DNS rebinding) and read from and post to the API. While the service listens on loopback with no token, a request whose `Host` or `Origin` header does not name this machine now gets `421`; `HYDRA_UMC_HIL_BRIDGE_ALLOWED_HOSTS` lists other names to accept (comma separated). A service with a token is not affected.
- **A zone state dated in the future is refused sooner:** up to 2 seconds ahead of the clock was accepted; the limit is now 0.5 seconds.

- **A passed trajectory is sent in its order and at its pace:** the points of a verdict of the twin were matched one joint at a time, so the last point could be sent first, or joints of different samples combined into a posture nobody checked. By default every joint of a sample now goes before the next sample (a sender must send all of them), and a sample is not started before its time (`--twin-pass-early-ms`, 50 ms of slack, `off` to check only the order). `--twin-pass-unordered` restores the old matching. `--twin-pass-ordered` is still accepted and is now the default.

## [0.1.9] - Registered twin verdicts, ordered points and isolated requests

- **A request that ends in a panic no longer costs a worker:** each request runs isolated, the worker (which also runs the watchdog) goes on, and the panic is counted in `workerPanics` of `GET /stats` and `hydra_umc_hil_bridge_worker_panics_total`.
- **The answer of `POST /route` and the audit say where an order went:** the header `X-Sink` and the `sink` field of the `outcome` and `watchdog` records are `recording`, `sim_robot` or `simulated_transport`, so a delivered order is not read as one that reached a robot.
- **The readers of what other services answer are fuzzed with a fixed seed:** 100000 mangled time stamps, zone states, collision predictions and HTTP answers, non ASCII text included, never panic and never let a command through without a recent `READY`.
- **The reader of joint limits is tested on the same questionable files as HYDRA-UMC-PHYSICS-REPLICA:** `src/urdf_invalid/` with a table that says what each reader does and where they differ on purpose (a missing `<limit>` or bound is refused here, a joint that follows another cannot be commanded).
- **Key and token files saved with a byte order mark are read:** a file written by an editor of Windows as "UTF-8 with BOM" kept the mark in front of the secret, so the tokens of the server were refused. The mark is dropped now; a file in another encoding (UTF-16) is refused.
- **A verdict of the twin can be registered once and named by each command:** `POST /twin-pass/register` takes the verdict with all the samples of its trajectory (up to 4 MiB; a command is limited to 16 KiB, so a long trajectory could never travel inside one), checks it as for a command and keeps at most eight; a command then carries `twin_pass_ref` with the nonce. `twin_pass` inside the command works as before.
- **The points of a passed trajectory can be required in order:** `--twin-pass-ordered` (or `HYDRA_UMC_HIL_BRIDGE_TWIN_PASS_ORDERED=1`) refuses a point of a joint that is not the next one of the verdict. Off by default.

## [0.1.8]

- **The build notes say that `tools/ci_validate.py` also needs Python 3.10 or newer:** the requirement was only given for the tests, so a checkout with an older interpreter failed the validation with no hint why. The eight README files carry the same line.
- **With the twin-pass switch on, a trajectory of several joints can be run:** the points already sent were remembered by sample only, so sending the elbow of a sample used up the shoulder of the same sample and the command for it was refused as already sent. They are now remembered per sample and joint: every joint of every sample is still good for one command, and a verdict is not used up by a command for another joint. Test added in the module that holds the ledger.
- **A time stamp from the zone monitor with a multi-byte character in its offset is refused instead of stopping a worker thread:** the offset (`+hh:mm`, `+hhmm`, `+hh`) is read with checked slices, so `2026-01-02T03:04:05+1é2` gives no time and the command is refused like any other unreadable stamp; three tests cover it.
- **`uncertified` counts only the refusals for lack of a valid certificate:** a stale command and a refusal of `twin_pass` were also added to it, so the series showed network delays as forged certificates; they keep their own counters (`staleCommands`, `blockedByTwinPass`) and two tests check that they no longer move `uncertified`.
- **`compare-dynamics` no longer says "within the limit" for a comparison that compared nothing:** an empty recording, or one whose times do not overlap the simulated time, exits with code 2 and names the joints; without `--max-deviation` the answer carries `within_limit: null` instead of `true`.

- Build version synchronized with `hydra-umc.project.json` and the repository-native version source.

## [0.1.7]

- **Comments describe what the code does, not what it used to do:** the notes in the source and the tests say the present behaviour and the reason for it. Comments only: no behaviour changes.
- **The SDK pin and the shared tools are up to date:** the SDK dependency names the newest release tag, and the shared tools are the canonical copies again.
- **The simulated clock of the scenarios no longer fails the lint of the service binary:** `SimClock::new`, `SimClock::advance`, `with_clock` and `with_down_window` are only used by the tests, so `cargo clippy -D warnings` called them dead code in the binary and the CI of main failed. They now say so (`allow(dead_code)` outside the tests). No change of behaviour.
- **The simulated transport can follow a clock that the scenario moves (the default is unchanged):** `SimClock` is a time that only moves when told to; with `with_clock` a delivered command is stamped with the clock plus the latency (`arrivals_ms`), and `with_down_window` takes the link down for an interval of that clock, so a real-mode command inside it is a transport failure and never reported as sent. Without a clock the transport looks at no time, exactly as before. 5 tests.
- **More tests for the signature code, the command shape and the metrics, a wider simulation bench and a coverage floor:** 16 new tests check SHA-256 at every padding boundary and HMAC against more reference vectors, the exact limits and the JSON shape of a joint command and of the mode, and the histogram buckets of the metrics (values on a bound, nonsense and huge durations, monotonic buckets). The Simulation bench now also sends bad arguments to the command line and starts the HTTP API on loopback to send it good and bad orders, and a coverage job fails when the line coverage falls under its floor.
- **`serve` forwards a real order only to a caller that proved who it is (switch `--allow-anonymous-real`, default: required):** a `POST /route` in `real` mode must carry the Bearer token or a valid identity of HYDRA-UMC-SERVER (a viewer never commands); without either it answers `401` and is not forwarded, wherever the address it came from, after the order has been written to the audit log (and counted in `unauthorized`). Simulation is not affected. `--allow-anonymous-real` (or `HYDRA_UMC_HIL_BRIDGE_ALLOW_ANONYMOUS_REAL=1`) is the bench setting that keeps the earlier behaviour; it is announced as a warning at every start. The `route` and `mirror` commands of the command line are unchanged. Four tests in `server.rs`; `docs/CLI_REFERENCE.md` lists the flag.
- **README: the platform statement:** a note says that where the README speaks of the CM5 it means the pilot bench that runs today, and that the target platform of HYDRA-UMC, an NVIDIA Jetson Orin NX 16 GB, is a design that has not been built or tested.
- **`build-test` runs the tests and the reference describes the joint limits:** the `build-test` script ran `cargo build --all-targets`, which compiled the tests without running them; it runs `cargo test --all-targets` now. `docs/CLI_REFERENCE.md` said the bridge did not know the joint list, limits or units; with `--urdf FILE` it does (a real command for an unknown joint or a position outside its range is refused and counted), and the text now says so, and that the positions are in the units of the URDF.

- **Every loader of the `serve` command line is tested on its own:** a switch that is off asks for nothing else, an option without its switch is refused, a number outside its bounds is named with the bounds, a token shorter than 16 characters is refused, the key file of the twin must hold a valid key, a pass file that requires the verdict does not start without the key and the robot name, and a bad URDF is named. Line coverage of `main.rs` goes from 34 % to 58 % and that of the whole program from 91.1 % to 93.6 %.

- **A `compare-dynamics` command sets the rigid-body simulation against a real arm:** `compare-dynamics --simulator PATH --urdf ROBOT.urdf --recording FILE [--joints ...] [--velocities ...] [--torques ...] [--duration S] [--dt S] [--max-deviation RAD]` runs the `simulate` command of the physics replica (a local program, fixed arguments, no shell), reads a recording of joint positions (`{"joints": [...], "samples": [{"t_s": ..., "positions": [...]}]}`) and prints the largest and the root-mean-square deviation of each joint, with exit 1 when one is over the limit. The simulation is a model, so the result is evidence = simulator until a real arm has been recorded.

- Build version synchronized with `hydra-umc.project.json` and the repository-native version source.

## [0.1.6] - A visible simulation bench: the workflow "Simulation bench" runs the tests with the Rust 1.85.1 toolchain and routes commands through the simulated transport and the interlock, checking the exit codes of the command line, on... (and 1 more changes)

- **A visible simulation bench:** the workflow "Simulation bench" runs the tests with the Rust 1.85.1 toolchain and routes commands through the simulated transport and the interlock, checking the exit codes of the command line, on every push, by hand and once a week; `docs/SIMULATION.md` says what it exercises and what it cannot show.

- **A position that is not a number never passes the joint limits:** `JointLimits::check` refuses NaN and infinite positions for every kind of joint, not only the bounded ones (a NaN is neither below the lower limit nor above the upper one, so it passed every comparison). The command protocol already refused such a position; this is the second line of defence. 3 tests, plus 4 on the edges of the validity window of the watchdog.

## [0.1.5] - The pass verdict of the twin can be required before the real robot moves (requiretwinpass, off by default): with the switch on, a real command is forwarded only if its request carries the verdict signed by the twin for its... (and 3 more changes)

- **The pass verdict of the twin can be required before the real robot moves (`require_twin_pass`, off by default):** with the switch on, a real command is forwarded only if its request carries the verdict signed by the twin for its trajectory and the samples it was made for. The bridge recomputes the SHA-256 of the samples, checks the Ed25519 signature, the robot (`--twin-robot-id`), the window and that the command is a point of the trajectory not sent yet (each point is good for one command; `fail` and `incomplete` allow nothing). `--require-twin-pass` turns it on and locks it; an administrator of the server changes it otherwise with `POST /settings/twin-pass` (a confirmation is needed), and `--twin-pass-file` keeps it. `GET /stats` adds `requireTwinPass` and `blockedByTwinPass`.

- **The build test of the repository compiles only on CI or when allowed:** for the stacks that compile (`rust`, `go`, `android`, `flutter`, `firmware-c`), `tools/build_test.py` prints `BUILD_TEST=SKIPPED` with exit status 2 on a plain PC, never a pass; `ALLOW_LOCAL_BUILD=1` allows it and a CI runner always may. The `python` and `node` stacks are not locked.

- **The identity of HYDRA-UMC-SERVER, off by default (`serve --identity-key-file FILE`, or `HYDRA_UMC_HIL_BRIDGE_IDENTITY_KEY_FILE`):** the service verifies the signed token (HS256 JWT with `exp`, `username` and `role`) that the server issues at login and accepts it next to its own token. A viewer may read but not change, and a request with no credential is refused even on loopback, `GET /health` and `GET /stats` included: nothing is open. An address that is not loopback no longer needs a token of the service. The key is the signing key of the server, read from a file that only the group of the service may read, at least 32 characters; without the switch nothing changes.

- **A uniform `GET /health`, closed by default, and the manifest declares it:** `serve --health-open` (or `HYDRA_UMC_HIL_BRIDGE_HEALTH_OPEN=1`) makes the bridge answer `GET /health` with `{"status": "ok", "service": ..., "version": ...}`, the same body in every service of the family; without the switch the route answers `404` like a route that does not exist, with or without a token. A caller that is not on loopback must present the bearer token of the bridge (`401` otherwise), and a service without a token never answers it. The body carries no path, configuration or secret, and `service.health_path` of the manifest is `/health` now (the health checks ask `/stats` after a `404`). 4 tests.

## [0.1.4] - Recording and replay of HIL sessions through the data lake, the state of the safety zones in the interlock and Prometheus metrics

- **The state of the protected zones is one more condition of the interlock (off by default).** `serve --safety-zones-url http://HOST:PORT` (with `--safety-zones-token-file`, `--safety-zones-timeout-ms`, default 500, and `--safety-zones-max-age-ms`, default 5000) asks `GET /state` of HYDRA-UMC-SAFETY-ZONES before a real command is routed: only a `READY` said within the age limit lets the command go on to the rest of the interlock. `WARNING`, `DANGER`, `INHIBITED`, `FAULT`, a monitor that does not answer or has no verdict yet, and a state whose time cannot be read all refuse it (`409` when the zones are not clear, `503` when there is no usable state), before its certificate is used up. Simulation commands are not asked about. `GET /stats` reports `zonesChecked`, `zonesBlocked`, `zonesUnavailable` and `zonesLast`, and the audit log records each check as `safety_zones`.
- **Sessions are recorded in the data lake and can be replayed (off by default).** `serve --record-url http://HOST:PORT` (with `--record-session`, `--record-token-file` and `--record-timeout-ms`) sends every command the bridge decides, with what happened to it, and every position read back by `POST /measured`, to HYDRA-UMC-DATALAKE as the samples of one session (`sourceId` `hil-<session>`, `kind` `hil_command` or `hil_measured`). Recording goes through a bounded queue and a writer thread: it never waits for the lake and never changes the decision of a command; samples that the lake does not take are counted (`sessionDropped`, `sessionFailed`). No certificate, token or address is recorded. With `--replay` (and `--replay-max-points`, default 20000) `POST /replay` reads a session back and runs its commands again in simulation mode only, whatever mode they were recorded in, and reports how many would now fall outside the joint limits of the URDF (`regressions` counts the real orders that were delivered before).
- **`GET /metrics` says why a command was refused and how long `/route` took.** `hydra_umc_hil_bridge_refused_total{reason=...}` counts the refusals by reason (interlock, certificate, stale window, limits, collision shadow, safety zones, audit) and `hydra_umc_hil_bridge_route_seconds` is a histogram of the time taken to answer `POST /route`, per mode, for the monitoring of the node-healing and orchestration services.

- **The collision shadow can be enforced.** `serve --collision-shadow-enforce` (needs `--collision-shadow`; off by default, where the shadow only informs) asks the twin about a real command BEFORE it is routed, inside the wait budget of `--collision-shadow-timeout-ms`: a command the twin predicts a contact for is refused with `409` (`blockedBy: collision_shadow`), and a command the twin could not check in time (no answer, the route off, a refusal) is refused with `503` (`collision_shadow_unavailable`). A command is never sent unchecked while it is enforced; the interlock and the certificates still decide afterwards. `GET /stats` reports `shadowEnforce`, `shadowBlocked` and `shadowUnavailable`, `/metrics` the two counters, and the audit log records each refusal. Simulation commands are not asked about.
## [0.1.3] - Hardware-in-the-loop with no robot and GET /metrics in the Prometheus format

- **Hardware-in-the-loop with no robot (`serve --sim-robot`) and `GET /metrics`.** The commands, and the stops of the watchdog, are delivered to the simulated robot of the twin (`--sim-config` there) instead of a recording; the interlock, the certificates, the limits and the audit work as with a robot. `GET /metrics` gives the counters of the bridge as Prometheus text, behind the token.

## [0.1.2] - Collision prediction of the twin asked in shadow and a bridge that tells the twin where the real joints are

- **Collision prediction of the twin, asked in shadow.** `serve --collision-shadow` (off by default; needs `--twin-url`; `--collision-shadow-timeout-ms` sets the wait) asks `POST /predict/collision` of the twin after each real command that was delivered, naming the joint and the commanded position, and records whether the twin predicts a contact with a zone or with the robot itself: in the audit log (`collision_shadow`), in `GET /stats` (`collisionShadow`, `shadowPredictions`, `shadowWouldBlock`, `shadowFailures`, `shadowLast`) and in the header `X-Collision-Shadow` of the answer of `POST /route`. It only informs: it is asked after the command went, so it never blocks a command or changes the decision of the interlock, and a twin that gives no answer is `failed`, never `clear`. Without the switch nothing is asked and the answers are as before. Not tried with a real robot.

- **The bridge tells the twin where the real joints are.** `serve --twin-url http://HOST:PORT` (with `--twin-state-token-file` and `--twin-timeout-ms`) reports every delivered real command to `POST /interlock/state` of the twin as `commanded`, and `POST /measured` reports the position the controller read back as `measured` (`src/twin_link.rs`, `docs/CLI_REFERENCE.md`). The report has a per-joint `seq` made from the clock, so it keeps growing after a restart, and is sent after the lock of the real orders is released. A report that cannot be delivered does not undo the command: it is counted (`twinReports`, `twinReportFailures`), `GET /stats` shows `twinInSync`, the audit log gets a `twin_report` record and the answer of `/route` carries `X-Twin-Report`. Without `--twin-url` nothing changes. Tested with a simulated link that is down, a canned HTTP peer and, by hand, against the real twin.

## [0.1.1] - The test count out of the manifest notes and the universal README

- **The notes of the project manifest no longer carry a hand-written test count:** the counts went out of date at every change; the number of tests is stated by the README, which is checked against the code.
- **README in the universal layout:** the README and its seven translations follow the layout that the four families share (22 sections in a fixed order), with an architecture picture and a repository-structure picture drawn from `docs/architecture.json` and `docs/structure.json`; the CI validator checks both pictures and the file tree. Where the repository has a service or an MQTT transport, the README now says how to start it and which environment variables it reads.

- **The layout of the README is checked in the CI:** the validator runs `tools/universal_readme_check.py` and lists, as a warning, what differs from the universal layout of the README.

## [0.1.0] - The joints and ranges of the robot come from its URDF and requests are served by several workers

- **The joints and ranges of the robot come from its URDF.** `serve --urdf FILE` (or `HYDRA_UMC_HIL_BRIDGE_URDF`) reads the joints with `roxmltree` (`src/limits.rs`): a real command for a joint the URDF does not have, for a fixed joint or for one that follows another (`<mimic>`), or for a position outside the `lower`/`upper` of its `<limit>` is blocked before its certificate or its lease is used, and counted in `GET /stats` (`outsideLimits`, `urdfLimits`). A `continuous` joint has no position limit; a `<limit>` that is missing, inverted or not a number stops the start instead of meaning "no limit". Simulation mode is not gated by the limits. Without `--urdf` nothing changes and the start says so.
- **Requests are served by several workers.** `serve --workers N` (1 to 256, default 8): a client that sends half a request, or a body that never arrives, holds one worker and not the bridge. The real orders are still decided one at a time under one lock (the lease of a joint, the nonces of the certificates and the audit log never see two orders at once), the body is read and the answer is written outside the lock, and every worker runs the watchdog between requests. Tests: a stuck request line and a stuck body while others are answered, the watchdog stopping a joint while workers wait for a stuck client, and 80 orders from 16 senders counted and recorded exactly once.
- **A real command is a lease, and the bridge stops the joint by itself when it runs out.** A real command carries `issued_at_ms`, `valid_for_ms` and a `seq` (`src/watchdog.rs`): an expired command, one from the future, one good for longer than `--max-valid-for-ms` (default 1000) or one not newer than the last for its joint is blocked before its certificate is used up, and when a delivered command's window ends with no newer valid command, the watchdog stops the joint, records it in the audit (`watchdog_stop`) and counts it in `GET /stats` (`staleCommands`, `watchdogStops`, `activeLeases`). Real commands without a window are refused unless `--allow-undated-commands` is given (announced at every start). The stop reaches the same recording sink as the commands: no transport is wired in yet, and nothing was tried against hardware.
- **A real command needs a risk certificate signed by the twin.** The report that gates a command in `real` mode is no longer the one the caller writes: the request carries `certificate`, an Ed25519 signature of HYDRA-UMC-TWIN over the report for exactly that joint and position (`src/certificate.rs`, `docs/INTERLOCK_CERTIFICATE.md`). The bridge holds only the public key (`--twin-public-key-file`) and blocks a certificate that is forged, for another command, older than `--certificate-max-age-ms` (default 2000), dated in the future or already used (the last 8192 nonces are remembered). With no key configured the real mode blocks every command and says why; `--allow-unsigned-risk` (bench use, announced at every start) believes the report of the caller again. Simulation mode is unchanged. `/stats` says whether the mode is certified and counts the refusals.
- **Every real order is accounted for.** Each one leaves an `order` record (the caller from `X-Hydra-Caller`, the peer address, whether the Bearer token was presented, the certificate key and nonce) before the interlock is asked and an `outcome` record after. `--audit-log FILE` appends them as JSON lines, and an order whose record cannot be written is refused with 503 and not forwarded; `GET /audit` lists the last 200. A test vector shared with HYDRA-UMC-TWIN and checked against an independent RFC 8032 implementation, a test against both real binaries by hand, and 26 new tests (86 in all).
- **Optional Bearer token for the HTTP API.** `serve --token-file FILE` (or `HYDRA_UMC_HIL_BRIDGE_TOKEN`, at least 16 characters) makes every request but `GET /stats` carry `Authorization: Bearer <token>` (constant-time comparison); `GET /stats` reports how many requests were refused. On loopback no token is needed; any other address is refused at start without one.
- The manifest declares the health route of the service (`/stats`), so the service registry, the ecosystem status of the server and the watchdog know where to probe it.
- Building no longer changes the version; raising it is the explicit `bump` command (`python tools/hydra_project_tool.py bump`). The build scripts only report the version they built, and CI fails if a build script runs a bump.
- The banner follows the animated style of the ecosystem banners, with the name, the kind and the technologies of the project.
- Added `tools/hydra_project_tool.py`: the same `validate`, `test`, `version`, `status` and `bump` commands in every repository. The checks run with `HYDRA_UMC_CI=1` and fail if the version changes; only `bump` changes it.

## [0.0.9] - Maturity lowered to functional

- Build version synchronized with `hydra-umc.project.json` and the repository-native version source.
- The licence is written as GPL-3.0-or-later in every header and in the package metadata.
- Maturity is functional: nothing here has been verified on real hardware yet.

## [0.0.8] - The HTTP API refuses browser-style requests and invalid commands

- `POST` requests must be declared as `Content-Type: application/json` (`415` otherwise) and are refused with `403` when they carry an `Origin` header: a web page could send a "simple" cross-site `POST` (`text/plain`, no preflight) to the loopback port and reach `/route`.
- A command is validated before it is routed: an empty or over-long joint name and a non-finite position (`NaN`, `inf`, `1e999`) are refused with `400` over HTTP and with exit code `2` on the CLI. The joint list, limits and units are still not known to the bridge.
- The simulated-transport fields of a `/route` request (`transport`) are refused with `400` unless the server is started with `--fault-injection`, so a deployed instance cannot be told to fake a link fault.
- A request body that is not valid UTF-8 is a `400` instead of a `413` (`413` stays for bodies over 16 KB).
- A known path with the wrong method (`GET /route`, `POST /stats`) answers `405` with an `Allow` header instead of `404`.
- CLI: a flag followed by another flag no longer takes it as its value (`--joint --position 1`), and a malformed `--distance` is an error instead of a silent `0.0`.
- `Cargo.lock` is now versioned so builds of this binary are reproducible; the manifest `build` command lost a stray trailing dot; the crate license is `GPL-3.0-or-later` like the rest of the family.
- `docs/CLI_REFERENCE.md`: fixed the unclosed code block in the real-mode examples, the stale version in the sample output and the `GET /stats` description; the README no longer lists a `build/` folder that does not exist, states every condition that blocks a real command, and counts 47 tests.
- **`GET /stats` now reports real process-lifetime counters** (new
  `Stats` struct in `server.rs`): it used to return a hardcoded static JSON
  body, since each request built a fresh `Bridge`/`RecordingSink` with
  nothing persistent to aggregate. Tracks real routed/blocked/transport-
  failure/mirror/malformed/not-found counts across the server's own
  request loop (single-threaded, so plain counters need no locking). New
  regression test drives one of each real outcome through `/route` and
  `/mirror`, then confirms `/stats` reflects every one of them.
- Added a deterministic test proving that commands confirmed by one local
  `SimulatedTransport` retain issue order. It deliberately does not claim a
  future network transport has that guarantee: a real transport must provide
  its own sequence and acknowledgement evidence before hardware validation.

## [0.0.7] - The interlock fails closed: no twin report, a NaN distance or under 5 cm of clearance block a real command

- In `real` mode a command without a twin risk report is now `BlockedByInterlock` ("no twin risk report"): the report used to default to "no collision" and the caller sends it in the same request, so omitting it was enough to reach the hardware. Simulation mode is unchanged.
- A NaN distance and less than 5 cm of clearance (`MIN_CLEARANCE_M`) also block, even when `collision_imminent` is false; the old test that allowed 1 mm of clearance now asserts the opposite.
- New `--clear-distance METERS` on `route` supplies a clear report; the HTTP `risk` field is required in real mode.
- Request bodies over 16 KB are refused with `413` instead of being read without a limit.
- 9 new tests (35 in total); `docs/CLI_REFERENCE.md`, the 7 READMEs and a Portuguese README say so.

## [0.0.6] - Simulated, blocked and failed-delivery outcomes are named everywhere

- Every routed command now reports a stable outcome kind (`sent_real`,
  `sent_simulation`, `blocked_by_interlock`, `transport_failure`) and whether it was
  delivered: as `X-Outcome-Kind` and `X-Delivered` headers on the HTTP route response
  and as one operational log line per command (mode, kind, delivery, reason). The JSON
  body is unchanged. Two new tests.

## [0.0.5]

- **Fixed CI**: `cargo fmt --check` was failing on `src/bridge.rs`/
  `src/server.rs` (unwrapped lines), and `cargo clippy -- -D warnings`
  was failing on `std::io::Error::new(ErrorKind::Other, e)` (now
  `std::io::Error::other`, clippy's own suggested idiom). No behavior
  change - `cargo test`: 23/23 passing throughout.

## [0.0.4] - Real v0: JSON/HTTP server mode, plus CM5 deployment

- **`protocol.rs`/`interlock.rs`/`bridge.rs`** - `JointCommand`, `Mode`,
  `TwinRiskReport`, `RouteOutcome` gained `Serialize`/`Deserialize`
  derives (behavior-preserving, additive only) so `server.rs` can hand
  them straight to `serde_json` without a second, parallel JSON shape.
  `Mode` serializes as lowercase (`"real"`/`"simulation"`), matching the
  CLI's own `--mode` values.
- **`server.rs`** (new) - `POST /route` and `POST /mirror` reach the
  exact same `Bridge::route_command()`/`Bridge::mirror_command()` the
  CLI's own `route`/`mirror` subcommands already run, over a real
  `tiny_http` server (blocking, no async runtime - same convention as
  `HYDRA-UMC-TWIN`'s own `server.rs`). No real gRPC/WebSocket transport
  exists yet (see `Cargo.toml`), so both routes still only ever reach
  `RecordingSink`/`SimulatedTransport`, the same honest fakes the CLI
  already uses - this closes the "only reachable as a one-shot CLI" gap,
  not that still-deferred transport question. Real gap this closes:
  this project's own routing/interlock decision logic was only ever
  reachable as a one-shot CLI.
- **`main.rs`** - new `serve` subcommand (`--addr`/`--port`, default
  `127.0.0.1:8113`).
- **`systemd/hydra-umc-hil-bridge.service`** (new) - loopback-only unit
  for `HYDRA-UMC-OS/provisioning/install_hil_bridge.sh` (new, that
  repo), compiled as a release binary, same pattern as
  `install_twin.sh`.
- 8 new tests (`server.rs`'s own `#[cfg(test)]` module, real end-to-end
  HTTP over a raw `TcpStream`) - 23 total.

## [0.0.3] - Real v0: fail-safe transport layer, testable without hardware

- **`bridge.rs`** - `CommandSink::send()` now returns `Result<(), TransportError>` instead of `()`. `TransportError` is `Timeout { after_ms }` or `Disconnected`. `RecordingSink` always succeeds (unchanged behavior); a new `SimulatedTransport` implementation models a slow (`latency_ms > timeout_ms`) or disconnected (`connected: false`) link with no real hardware involved.
- **`bridge.rs`** - `RouteOutcome` gained `TransportFailure { reason }`: `route_command()` and `mirror_command()` now propagate a transport error as this outcome rather than ever reporting `SentReal`/`SentSimulation` when delivery wasn't actually confirmed - the interlock's `Block` and a transport failure are two distinct reasons a command can fail to reach hardware, and both must stop the bridge from claiming success.
- **`main.rs`** - `route` gained `--transport-latency-ms`/`--transport-timeout-ms`/`--transport-disconnected` (all optional, default behavior unchanged) so the fail-safe path is exercisable from the CLI without any real hardware. New exit code 3 for `TransportFailure`.
- 7 new tests (healthy/disconnected/timeout `SimulatedTransport` behavior including the `latency_ms == timeout_ms` boundary, real-mode routing never reporting `SentReal` on timeout or disconnection, and interlock block taking precedence over transport state). 14 tests total.
- Real verification beyond the test suite: `route --transport-timeout-ms 100 --transport-latency-ms 500` and `--transport-disconnected` both correctly report `TRANSPORT FAILURE` with exit code 3, never `SENT`.

## [0.0.2] - Real v0 mode-based routing and safety interlock

- `protocol.rs` - real `JointCommand` and `Mode` (Real/Simulation) types.
- `interlock.rs` - `assess_interlock()`: the real code-level enforcement of the "Safety Interlock" feature this README already advertised - blocks a real-hardware-bound command whenever a `TwinRiskReport` says a collision is imminent, trusting the twin's own conclusion rather than re-deriving one from a raw distance threshold. Advisory-blocking only, in the same spirit as HYDRA-UMC-SAFETY-ZONES's detect-vs-enforce boundary: this bridge can refuse to forward a command, physical enforcement still belongs to the firmware alone.
- `bridge.rs` - `Bridge::route_command()`: real mode-based routing, interlock-gated only in `Real` mode (`Simulation` mode is never gated - the point of simulating is to see a predicted collision, not have it swallowed). `Bridge::mirror_command()`: unconditional real-vs-virtual shadowing. `CommandSink` trait + `RecordingSink`, the one real (non-transmitting, honestly so) implementation today - no gRPC/WebSocket transport exists yet.
- `main.rs` - two new real subcommands: `route --mode real|simulation --joint NAME --position VALUE [--collision-risk] [--distance METERS]` and `mirror --joint NAME --position VALUE`. Bare invocation unchanged.
- 7 new real tests covering interlock decisions (allow/block/trusting the twin's own flag) and routing (simulation always sent, real gated, blocked commands never reach the real sink, mirroring reaches its sink regardless of mode).
- Real verification beyond the test suite: ran `route`/`mirror` for all 4 real outcomes (real-mode sent, real-mode blocked, simulation-mode sent ungated despite risk, mirrored) and confirmed each printed message and exit code.

- `build.sh` called `bump_manifest_version.py` (no `--sync`) as its very first line, before also calling `bump_version.py` later - the same double-bump pattern seen in other Rust projects in the ecosystem. Rewritten to bump the native version first, then sync the manifest. `build.sh`/`build.bat` now also run `cargo test` and use the ecosystem's no-autoclose pattern for the first time in this project; `run.sh`/`run.bat` now forward arguments.

## [0.0.1] - Initial scaffolding

- **`src/main.rs`** - minimal real entry point. No bridge logic yet - the real-time link between HYDRA-UMC-TWIN's simulation and real hardware-in-the-loop I/O lands in a later pass.
- **`Cargo.toml`** - crate metadata, no runtime dependencies yet.
- **`build.sh` / `build.bat`**, **`run.sh` / `run.bat`** - `cargo build --release` and run the resulting binary.
