# ----------------------------
# 1. Build stage
# ----------------------------
FROM rust:alpine AS builder
LABEL authors="seized"

WORKDIR /app

# Now copy full source
COPY . .

# Build both binaries
RUN cargo build --release -p generator -p api_server


# ----------------------------
# 2. Runtime stage
# ----------------------------
FROM alpine:latest

WORKDIR /app

# Install runtime dependencies (TLS certs etc)
RUN apk update && apk upgrade

# Copy binaries from builder
COPY --from=builder /app/target/release/generator .
COPY --from=builder /app/target/release/api_server .

# Expose API port
EXPOSE 8080
