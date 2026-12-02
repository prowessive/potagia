FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install --no-install-recommends -y ca-certificates \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/potagia /usr/local/bin/potagia
COPY magia ./magia

ENV BIND_ADDRESS=0.0.0.0:3000

EXPOSE 3000

CMD ["potagia"]