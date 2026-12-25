# Build context: the repository root.
# renovate: datasource=crate depName=cargo-chef
ARG CARGO_CHEF_VERSION=0.1.78

FROM rust:1.100.1-alpine3.24@sha256:8dff9d92dbf2ec89a5f1dca2cc9f1e8fff245268023e8697a1c219c5c175f31d AS chef
ARG CARGO_CHEF_VERSION
RUN cargo install cargo-chef --locked --version "${CARGO_CHEF_VERSION}"
WORKDIR /usr/local/src/cinelist

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /usr/local/src/cinelist/recipe.json recipe.json
RUN cargo chef cook --release --locked --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked --package cinelist-api --package cinelist-healthcheck \
 && addgroup -S -g 65532 cinelist \
 && adduser -S -D -H -u 65532 -G cinelist -h /nonexistent -s /sbin/nologin cinelist

FROM scratch
COPY --from=builder /etc/passwd /etc/group /etc/
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=builder /usr/local/src/cinelist/target/release/cinelist-api /usr/local/bin/cinelist-api
COPY --from=builder /usr/local/src/cinelist/target/release/cinelist-healthcheck /usr/local/bin/cinelist-healthcheck
ENV BIND_ADDR=0.0.0.0:8080
USER 65532:65532
EXPOSE 8080
HEALTHCHECK --timeout=3s CMD ["/usr/local/bin/cinelist-healthcheck", "BIND_ADDR", "/healthz"]
ENTRYPOINT ["/usr/local/bin/cinelist-api"]
