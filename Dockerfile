# Build stage
FROM rust:1.75-slim AS builder

WORKDIR /app

# Install build dependencies for SQLite
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* ./

RUN mkdir src && echo "fn main() {}" > src/main.rs

RUN cargo build --release && rm -rf src

COPY src ./src

RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/financial-api /app/financial-api

RUN mkdir -p /app/data

ENV HOST=0.0.0.0
ENV PORT=8080
ENV DATABASE_PATH=/app/data/financial.db
ENV RUST_LOG=info

EXPOSE 8080

CMD ["./financial-api"]