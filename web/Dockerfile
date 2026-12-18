# Build context: the repository root.
FROM node:26.13.0-alpine3.24@sha256:8996bb5821d62a8fd9bb27c1cb07462f3fdce6e47d640c6a881ead0b064ce216 AS web
WORKDIR /usr/local/src/cinelist/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM joseluisq/static-web-server:2.44.4@sha256:9816c7236b4ff2b591f0866870943efd56887803bf6fd4e7d7195790933b58d9 AS server

FROM scratch
COPY --from=server /static-web-server /usr/local/bin/static-web-server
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
ENTRYPOINT ["/usr/local/bin/static-web-server"]
