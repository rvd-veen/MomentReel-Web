FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY web ./web
RUN cargo build --release --locked

# Jellyfin's image brings an FFmpeg with the Intel drivers for Quick Sync.
FROM jellyfin/jellyfin:latest
RUN apt-get update \
 && apt-get install -y --no-install-recommends fonts-dejavu-core tzdata \
 && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/momentreel-web /usr/local/bin/momentreel-web
ENV DATA_DIR=/data PORT=8080 TZ=UTC
EXPOSE 8080
HEALTHCHECK NONE
ENTRYPOINT ["/usr/local/bin/momentreel-web"]
