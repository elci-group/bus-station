# Bus Station 🚌✨

`bus-station` is a deterministic, low-latency D-Bus proxy with controlled fallback stubbing for session-bus-dependent desktop applications. It intercepts traffic between applications (like Chromium) and the real D-Bus session bus, providing a man-in-the-middle proxy and resilient fallbacks when the session bus is unavailable or malfunctioning.

## Key Features

- **Deterministic D-Bus Proxying:** Sits between the application and the actual system/session buses, preserving message serials, unique names, and signal broadcast semantics.
- **Controlled Fallback Stubbing:** Replaces missing or crashing services (e.g., `org.freedesktop.login1`) based on configurable stub fidelity tiers to prevent undefined behavior in clients.
- **Runtime Modes:** Allows running the proxy in different configurations (Transparent, Resilience, Analysis) depending on deployment needs.
- **Async Runtime:** Fully asynchronous core built on `tokio` and `zbus`, ensuring per-connection ordering is preserved.
- **Structured Logging:** Emits structured JSON logs via `tracing` for seamless integration into centralized logging systems.

*Note: Dynamic WASM routing and eBPF integration are currently experimental and treated as opt-in observability and policy layers.*

## Runtime Modes

`bus-station` explicitly defines runtime modes to control its behavior:

- **Transparent Mode:** Strict bit-for-bit proxying. No mutation or fallbacks.
- **Resilience Mode (Default):** Controlled fallback stubbing enabled for known brittle services.
- **Analysis Mode:** Logging and eBPF telemetry enabled, but strictly read-only (no mutation).
- **Fuzz Mode (Experimental):** Active mutation and fault injection for client testing.

## Stub Fidelity Tiers

When a service is missing, `bus-station` provides fallbacks at different levels of fidelity to prevent client infinite loops or silent misbehavior:

- **Tier 0:** Null/No-op (Drop messages)
- **Tier 1:** Static responses
- **Tier 2:** Stateful emulation (Coming soon)
- **Tier 3:** Spec-compliant simulation (Coming soon)

## Prerequisites

- **Rust:** Latest stable Rust toolchain (1.75+ recommended).
- **X11 Environment:** Requires an active X server or Xwayland instance.
- **Linux:** Requires a Linux environment.

## Installation

Clone the repository and build the project using Cargo:

```bash
git clone https://github.com/elci-group/bus-station.git
cd bus-station
cargo build --release
```

The compiled binary will be located at `target/release/bus-station`.

## Usage

You can run `bus-station` directly or via `cargo`. Pass the command and arguments for the application you wish to wrap:

```bash
# Using cargo
cargo run --release -- /usr/bin/chromium --no-sandbox

# Using the binary directly
./target/release/bus-station /usr/bin/chromium --no-sandbox
```

*Note: The `--` separator is optional but recommended if the child application's arguments might conflict with standard flags.*

## Contributing

Contributions are welcome! Please format your code with `cargo fmt` and run the linter `cargo clippy` before submitting a pull request.

For internal development guidelines, refer to [AGENTS.md](./AGENTS.md).

## License

This project is licensed under the MIT License.
