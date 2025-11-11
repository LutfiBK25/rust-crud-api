# ---------- Builder Stage ----------
FROM rust:1.88 as builder

WORKDIR /usr/src/app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Prepare for SQLx offline mode
ENV DATABASE_URL=postgres://postgres@localhost/none
ENV SQLX_OFFLINE=true

# Install SQLx CLI
RUN cargo install sqlx-cli --no-default-features --features postgres

# Prepare and build
RUN cargo sqlx prepare
RUN cargo build --release --locked

# ---------- Runtime Stage ----------
FROM debian:12-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl-dev \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /usr/local/bin

# Copy the binary from builder stage
COPY --from=builder /usr/src/app/target/release/rust_crud ./

ENV RUST_LOG=info
EXPOSE 8080

CMD ["/usr/local/bin/rust_crud"]
