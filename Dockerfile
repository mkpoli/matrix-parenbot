FROM rust:1.98-slim AS builder

WORKDIR /src
COPY Cargo.toml Cargo.lock* ./
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /src/target/release/matrix-parenbot /usr/local/bin/matrix-parenbot

VOLUME ["/data"]
ENTRYPOINT ["matrix-parenbot"]
CMD ["--config", "/data/config.toml"]
