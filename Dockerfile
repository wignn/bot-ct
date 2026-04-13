FROM rust:1.94-bookworm AS builder

WORKDIR /app


COPY Cargo.toml Cargo.lock* ./

COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim AS runtime

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/kucing-raja /usr/local/bin/kucing-raja

# Default config path expected by the app
COPY config.toml /app/config.toml

CMD ["kucing-raja"]
