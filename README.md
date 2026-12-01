# Potagia

A small Rust web application that serves a Spanish HTML homepage displaying **¡Magia Potagia!**.

## Run

Start the server with:

```bash
cargo run
```

Open <http://127.0.0.1:3000/> in a browser. The server binds to `127.0.0.1:3000` by default.

## Configuration

- `BIND_ADDRESS` sets the socket address, for example `0.0.0.0:3000` when the service must be reachable outside its local host.
- `RUST_LOG` selects the log level and optional target filters; it defaults to `info`.
- `LOG_DIR` sets the log directory; it defaults to `logs/`.

Timestamped logs are written to both the console and a daily rotating file in the configured log directory.

## Test

Run the unit and router tests with:

```bash
cargo test
```