# Builder stage
FROM rust:bullseye as builder
WORKDIR /app

# Install required system dependencies (for SSL and potential C-deps)
RUN apt-get update && apt-get install -y libssl-dev pkg-config cmake

# Cache dependencies by building an empty shell first
# Copying Cargo files
COPY Cargo.toml Cargo.lock ./
# We must copy src to build successfully, even for dependency caching, 
# or we can use cargo-chef for better caching, but a standard build is fine for now.
COPY src ./src
COPY migrations ./migrations
COPY .env.example .env

# Build the headless binaries (sidecar and scraper). 
# We do not build the dashboard (GUI) in Docker.
RUN cargo build --release --bin sidecar --bin scraper

# Runtime stage
FROM debian:bullseye-slim
WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates libssl1.1 && rm -rf /var/lib/apt/lists/*

# Copy compiled binaries from builder
COPY --from=builder /app/target/release/sidecar /usr/local/bin/
COPY --from=builder /app/target/release/scraper /usr/local/bin/
COPY --from=builder /app/.env /app/.env

# Default port for sidecar
EXPOSE 8765

# By default, run the sidecar. The scraper can be run via a separate command or compose service.
CMD ["sidecar"]
