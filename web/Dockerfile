# Build context: the repository root.
FROM node:26.15.1-alpine3.24@sha256:dd6f241b9c59c6b93629e3b597f4581a834bce342b9834a68cd6cb264abe113f AS web
WORKDIR /usr/local/src/cinelist/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build \
 && addgroup -S -g 65532 cinelist \
 && adduser -S -D -H -u 65532 -G cinelist -h /nonexistent -s /sbin/nologin cinelist

FROM rust:1.100.1-alpine3.24@sha256:8dff9d92dbf2ec89a5f1dca2cc9f1e8fff245268023e8697a1c219c5c175f31d AS healthcheck
WORKDIR /usr/local/src/cinelist
COPY . .
RUN cargo build --release --locked --package cinelist-healthcheck

FROM joseluisq/static-web-server:2.44.1@sha256:94618e3d17802265a21926217e6f9e7832b311b6fbf5933684001739fafed06a AS server

FROM scratch
COPY --from=web /etc/passwd /etc/group /etc/
COPY --from=server /static-web-server /usr/local/bin/static-web-server
COPY --from=healthcheck /usr/local/src/cinelist/target/release/cinelist-healthcheck /usr/local/bin/cinelist-healthcheck
COPY --from=web /usr/local/src/cinelist/web/dist /usr/share/cinelist/public
COPY web/sws.toml /etc/cinelist/sws.toml
ENV SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8080 \
    SERVER_ROOT=/usr/share/cinelist/public \
    SERVER_CONFIG_FILE=/etc/cinelist/sws.toml \
    SERVER_FALLBACK_PAGE=/usr/share/cinelist/public/index.html \
    SERVER_HEALTH=true \
    SERVER_LOG_LEVEL=info
USER 65532:65532
EXPOSE 8080
HEALTHCHECK --timeout=3s CMD ["/usr/local/bin/cinelist-healthcheck", "SERVER_PORT", "/health"]
ENTRYPOINT ["/usr/local/bin/static-web-server"]
