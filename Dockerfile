FROM rust:1-bookworm AS builder
WORKDIR /app

RUN rustup target add wasm32-unknown-unknown && \
    ARCH=$(uname -m) && \
    if [ "$ARCH" = "aarch64" ]; then TRUNK_ARCH="aarch64-unknown-linux-gnu"; else TRUNK_ARCH="x86_64-unknown-linux-gnu"; fi && \
    curl -fsSL "https://github.com/trunk-rs/trunk/releases/download/v0.21.14/trunk-${TRUNK_ARCH}.tar.gz" | tar -xz -C /usr/local/bin

COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY migrations ./migrations

RUN cargo build --release -p events-service -p game-core -p simulator
RUN cd crates/frontend && trunk build --release

FROM debian:bookworm-slim AS runtime-base
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
WORKDIR /app

FROM runtime-base AS events-service
COPY --from=builder /app/target/release/events-service /usr/local/bin/events-service
EXPOSE 3001
CMD ["events-service"]

FROM runtime-base AS game-core
COPY --from=builder /app/target/release/game-core /usr/local/bin/game-core
COPY --from=builder /app/dist /app/dist
COPY migrations /app/migrations
COPY data /app/data
EXPOSE 3000
CMD ["game-core"]

FROM runtime-base AS simulator
COPY --from=builder /app/target/release/simulator /usr/local/bin/simulator
COPY data /app/data
CMD ["simulator"]

FROM caddy:2-alpine AS web-proxy
COPY --from=builder /app/dist /srv/web
COPY deploy/Caddyfile /etc/caddy/Caddyfile
