# Bus Station 🚌✨

`bus-station` is a D-Bus fault-tolerant abstraction and rerouting layer written in Rust. It intercepts traffic between applications (like Chromium) and the real D-Bus session bus, providing a man-in-the-middle proxy and fallbacks when the session bus is unavailable or malfunctioning.

## Key Features

- **D-Bus Proxying & Interception:** Sits between the application and the actual system/session buses, monitoring and proxying messages.
- **Fault Tolerance:** If the real D-Bus is unavailable, `bus-station` gracefully falls back to stubs (e.g., `org.freedesktop.login1`) and empty paths instead of crashing the application.
- **Dynamic Classification & Rerouting:** Employs modular classifiers (including Wasm plugins) and rerouting strategies to dynamically route, mock, or drop D-Bus requests based on context and failure modes.
- **eBPF Monitoring:** Built-in eBPF integration for advanced kernel-level network and process monitoring.
- **Async Runtime:** Fully asynchronous core built on `tokio` and `zbus`.
- **Structured Logging:** Emits structured JSON logs via `tracing` for seamless integration into centralized logging systems.

## Prerequisites

- **Rust:** Latest stable Rust toolchain (1.75+ recommended).
- **X11 Environment:** Requires an active X server or Xwayland instance.
- **Linux:** Requires a Linux environment (eBPF capabilities may require `CAP_BPF` or `root` privileges depending on your system configuration).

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

## Architecture Overview

1. **Supervisor (`src/runtime/supervisor.rs`):** The main orchestration layer. It establishes D-Bus connections, handles fallback routing if the session bus is missing, and provides the mock endpoints.
2. **Child Process Manager (`src/runtime/child.rs`):** Spawns and manages the lifecycle of the target application, injecting the proxy's D-Bus address via the `DBUS_SESSION_BUS_ADDRESS` environment variable.
3. **eBPF Monitor (`src/runtime/ebpf.rs`):** Low-level kernel hooks for advanced observability and traffic inspection.
4. **Classifier (`src/classifier/`):** Analyzes D-Bus traffic, detects anomalies, fuzzes inputs, and classifies errors to determine the appropriate routing action.
5. **Rerouter (`src/rerouter/`):** Contains the decision engine (including Wasm execution) to execute the fallback strategies (e.g., dropping messages, routing to a virtual bus, or returning null values).
6. **Stubs (`src/stub/`):** Contains mock implementations of standard D-Bus services (e.g., `login1`) to keep legacy applications happy when the real service is absent.

## Contributing

Contributions are welcome! Please format your code with `cargo fmt` and run the linter `cargo clippy` before submitting a pull request.

For internal development guidelines, refer to [AGENTS.md](./AGENTS.md).

## License

This project is licensed under the MIT License.
