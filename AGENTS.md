# AGENTS.md

Welcome to the `bus-station` repository! This document contains essential information to help AI agents and developers work effectively in this codebase.

## Project Overview

`bus-station` is a D-Bus fault-tolerant abstraction and rerouting layer written in Rust. It intercepts traffic between applications (like chromium) and the real D-Bus session bus, providing a man-in-the-middle proxy and fallbacks when the session bus is unavailable.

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
  - `supervisor.rs`: Connects to D-Bus, provides the `org.freedesktop.login1` stub, and handles fallback routing if the session bus is missing.
  - `child.rs`: Logic to spawn and manage the target child process.
  - `xserver.rs`: Ensures the X server is running before proceeding.
- `src/bus/`: Contains the actual D-Bus abstraction components (e.g., `proxy.rs` for man-in-the-middle, `null.rs`, `virtual.rs`).
- `src/stub/`: Provides D-Bus stubs for expected services (like `login1`).
- `src/classifier/` and `src/rerouter/`: Logic to classify D-Bus failures and decide routing actions (fallback strategies).

## Architecture & Patterns

- **Async Runtime**: Uses `tokio` extensively (`#[tokio::main]`, `tokio::spawn`). Any new I/O or long-running tasks should be async.
- **Logging**: Uses `tracing` and `tracing-subscriber` with structured JSON logging (`FmtSubscriber::builder().json()`). Use `info!`, `warn!`, `error!`, etc. from `tracing` with key-value pairs (e.g., `info!(event = "startup", message = "...")`). Do not use `println!`.
- **D-Bus Interaction**: Relies on the `zbus` crate for connecting to and serving D-Bus interfaces.
- **Error Handling**: Uses the `anyhow` crate for flexible, propagated error handling (`anyhow::Result<()>`).

## Important Gotchas & Conventions

- **Arguments Parsing**: The `main` function manually strips its own binary name and any `--` delimiter from `env::args()` before passing the remaining arguments to `runtime::child::run_child_process()`.
- **Stubbing**: The application specifically stubs out `org.freedesktop.login1`. When modifying D-Bus interactions, be aware that `bus-station` serves as a mock for some system services.
- **Fallback Mechanism**: When real D-Bus is unavailable, `bus-station` intentionally returns an empty string or `/dev/null` for the session address and relies on `classify_error` and `decide_action` to handle routing.
