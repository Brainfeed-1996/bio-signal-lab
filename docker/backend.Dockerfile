FROM rust:1.82-slim-bookworm AS builder
WORKDIR /build
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock* ./
COPY backend/Cargo.toml backend/Cargo.lock* ./backend/
COPY backend/signal-core/Cargo.toml backend/signal-core/Cargo.lock* ./backend/signal-core/
COPY backend/api-server/Cargo.toml backend/api-server/Cargo.lock* ./backend/api-server/
COPY python/pyo3-signal/Cargo.toml python/pyo3-signal/Cargo.lock* ./python/pyo3-signal/
RUN mkdir -p backend/src backend/signal-core/src backend/api-server/src python/pyo3-signal/src && echo "fn main() {}" >> backend/src/main.rs && echo "fn main() {}" >> backend/signal-core/src/lib.rs && echo "fn main() {}" >> backend/api-server/src/main.rs && echo "fn main() {}" >> python/pyo3-signal/src/lib.rs && cargo build --release -p api-server || true
COPY backend ./backend
COPY python ./python
RUN cargo build --release -p api-server
RUN mkdir -p binary && cp target/release/api-server binary/api-server

FROM debian:bookworm-slim
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*
COPY --from=builder /build/binary/api-server /usr/local/bin/api-server
COPY test-data ./test-data
ENV RUST_LOG=info
EXPOSE 8080
CMD ["api-server"]
