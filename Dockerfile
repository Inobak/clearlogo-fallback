FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release --no-default-features

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends tzdata curl && apt-get clean && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/clearlogo-fallback /usr/local/bin/clearlogo-fallback
ENV XDG_CONFIG_HOME=/data
VOLUME /data
EXPOSE 8766 8765
HEALTHCHECK --interval=60s --timeout=5s --start-period=20s --retries=3 CMD curl -fsS http://localhost:${WEB_PORT:-8766}/healthz || exit 1
ENTRYPOINT ["clearlogo-fallback", "--server"]
