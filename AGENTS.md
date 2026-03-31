# AGENTS.md

Welcome to the `bus-station` repository! This document contains essential information to help AI agents and developers work effectively in this codebase.

## Project Overview

`bus-station` is a deterministic, low-latency D-Bus proxy with controlled fallback stubbing. It intercepts traffic between applications (like chromium) and the real D-Bus session bus, providing a man-in-the-middle proxy and fallbacks when the session bus is unavailable.

## Strategic Direction & Scope

When modifying the architecture or adding features, please adhere to the following principles:

- **Semantic Correctness:** The proxy MUST preserve message serials, unique names, and signal broadcast semantics. Do not break D-Bus ordering or state.
- **Stub Fidelity:** Avoid naive null-stubs where possible. We categorize stubs into tiers (Tier 0: Null, Tier 1: Static, Tier 2: Stateful). Ensure stubs do not cause infinite client retries.
- **Separation of Concerns:** Keep the control plane (D-Bus proxying and stubbing) completely isolated from the observability plane (eBPF telemetry). eBPF must remain strictly optional and read-only.
- **Latency & Determinism:** D-Bus calls are often synchronous blocking RPCs. Keep latency on the critical path extremely low. Classification and rerouting must be deterministic by default.

## Essential Commands

As a standard Rust project, it uses `cargo` for build and dependency management.

- **Build**: `cargo build`
- **Run**: `cargo run -- [args_for_child_process]` (e.g., `cargo run -- /usr/bin/chromium`)
- **Test**: `cargo test`
- **Check/Lint**: `cargo clippy` and `cargo fmt`

## Code Organization & Structure

The codebase is contained entirely within `src/` and is organized into the following modules:

- `src/main.rs`: The entry point. Initializes tracing, ensures X server, starts the supervisor, and runs the child process.
- `src/runtime/`: Contains the core runtime orchestration.
  - `supervisor.rs`: Connects to D-Bus, provides stubs, and handles proxying.
  - `child.rs`: Logic to spawn and manage the target child process.
  - `xserver.rs`: Ensures the X server is running before proceeding.
  - `ebpf.rs`: (Experimental/Optional) Telemetry-only observability.
- `src/bus/`: Contains the actual D-Bus abstraction components (proxy, null, virtual).
- `src/stub/`: Provides D-Bus stubs for expected services (like `login1`), adhering to our fidelity tiers.
- `src/classifier/` & `src/rerouter/`: (Experimental) Logic to classify D-Bus failures and execute Wasm routing rules.

## Architecture & Patterns

- **Async Runtime**: Uses `tokio` extensively (`#[tokio::main]`, `tokio::spawn`). Any new I/O or long-running tasks should be async. **WARNING:** Ensure per-connection ordering is preserved when using async/await with D-Bus messages.
- **Logging**: Uses `tracing` and `tracing-subscriber` with structured JSON logging (`FmtSubscriber::builder().json()`). Use `info!`, `warn!`, `error!`, etc.
- **D-Bus Interaction**: Relies on the `zbus` crate for connecting to and serving D-Bus interfaces.
- **Error Handling**: Uses the `anyhow` crate for flexible, propagated error handling (`anyhow::Result<()>`).

## Important Gotchas & Conventions

- **Arguments Parsing**: The `main` function manually strips its own binary name and any `--` delimiter from `env::args()` before passing the remaining arguments to `runtime::child::run_child_process()`.
- **Stubbing**: The application specifically stubs out `org.freedesktop.login1`. When modifying D-Bus interactions, ensure you are not masking undefined behavior. Provide accurate static or stateful responses based on the defined fidelity tiers.
- **Fallback Mechanism**: When real D-Bus is unavailable, `bus-station` relies on explicitly defined runtime modes to handle fallbacks predictably, avoiding heisenbugs.
