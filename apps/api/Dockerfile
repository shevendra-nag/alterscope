FROM rust:1.90-bookworm AS build
WORKDIR /build
COPY apps/api/Cargo.toml apps/api/Cargo.toml
COPY apps/api/migrations apps/api/migrations
COPY apps/api/src apps/api/src
WORKDIR /build/apps/api
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -u 10001 -s /usr/sbin/nologin alterscope
COPY --from=build /build/apps/api/target/release/alterscope-api /usr/local/bin/alterscope-api
USER 10001:10001
EXPOSE 3001
CMD ["/usr/local/bin/alterscope-api"]
