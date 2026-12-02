# Potagia

A small Rust web application that stores and serves the files under `magia/` through PostgreSQL.

## Run

Set `DATABASE_URL` to a PostgreSQL connection URL for an existing maintenance database (normally `postgres`), then start the server:

```bash
export DATABASE_URL=postgres://postgres:password@localhost:5432/postgres
cargo run
```

On startup, the application creates the `magia` database when it does not exist, creates the `files` and `paths` tables, and replaces the contents of these application-owned tables with every regular file under `magia/`. The PostgreSQL role must be allowed to create databases. `files.file` stores the file bytes as `BYTEA`; each `paths` row maps a URL path to its file through `file_id`. The homepage and static assets are served from these database records.

Open <http://127.0.0.1:3000/> in a browser. The server binds to `127.0.0.1:3000` by default.

## Configuration

- `BIND_ADDRESS` sets the socket address, for example `0.0.0.0:3000` when the service must be reachable outside its local host.
- `DATABASE_URL` must point to an existing PostgreSQL database where the role can create the `magia` database.
- `RUST_LOG` selects the log level and optional target filters; it defaults to `info`.
- `LOG_DIR` sets the log directory; it defaults to `logs/`.

Timestamped logs are written to both the console and a daily rotating file in the configured log directory.

## Test

Run the unit and router tests with:

```bash
cargo test
```

## PostgreSQL integration test

Start a disposable PostgreSQL service and wait until it is healthy:

```bash
docker compose -f compose.integration.yaml up -d --wait
```

Run the integration test against it:

```bash
DATABASE_URL=postgres://postgres:postgres@127.0.0.1:55432/postgres cargo test --features postgres-integration-tests
```

Stop and remove the test service when finished:

```bash
docker compose -f compose.integration.yaml down
```

The example credentials and port are for local testing only. Supply production credentials through a secret-managed environment variable.

## Try the application with Docker Compose

Build the application image and start the web application with its PostgreSQL database:

```bash
docker compose up --build --wait
```

Open <http://127.0.0.1:3000/> in a browser to try the page. The web service is bound to the local machine only. View application logs with:

```bash
docker compose logs -f app
```

Stop the services and keep their named volumes with:

```bash
docker compose down
```

To also delete the demo database and log files, remove the volumes:

```bash
docker compose down --volumes
```

This Compose setup uses example credentials and is intended only for local testing, not production. On every application start, the contents of `files` and `paths` in the `magia` database are replaced with the files bundled from `magia/`; do not store user data in this demo database.