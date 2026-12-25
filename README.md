# CineList

[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/leroyguillaume/cinelist/badge)](https://scorecard.dev/viewer/?uri=github.com/leroyguillaume/cinelist)

A small web app to keep film lists with friends and pick tonight's film by
eliminating the others, one turn each, until a single one is left.

## Description

CineList replaces the shared phone note where a group keeps the films it wants
to watch. Each list holds films and a set of participants. When it is time
to watch something, a **selection** starts: participants take turns
eliminating a film from the list until one survives. You then say whether you
watched it — it leaves the list — or whether you could not find it, in which
case the film eliminated last takes its place.

- Films come and go freely, but a selection starts only when every
  participant gets the same number of turns (`films - 1` is a multiple of the
  number of participants); the app says how many films to add otherwise. The
  first player rotates from one selection to the next.
- A selection is played on one device, passed from hand to hand: participants
  are names in a list, not accounts.
- Every selection is kept: who eliminated which film, at which place, and how
  each film fared over time.
- Accounts are created by an administrator and activated through a single-use
  invitation link. There is no sign-up and no e-mail.
- The interface is available in French and English, and designed for phones
  first.
- It installs as an app from the browser, on a phone's home screen or a
  desktop, and offers to reload when a new version is deployed.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the design and the reasoning behind it.

## Getting started

### Prerequisites

- Docker, for the development database: <https://docs.docker.com/get-started/get-docker/>
- mise, activated in your shell, which installs everything else at the versions
  pinned in [mise.toml](mise.toml): <https://mise.jdx.dev/getting-started.html>

### Installation

```sh
git clone https://github.com/leroyguillaume/cinelist.git
```

```sh
cd cinelist
```

```sh
mise trust
```

```sh
mise install
```

```sh
task setup
```

### Configuration

The API is configured through environment variables (or the matching
`--kebab-case` flags, see `task run:api -- --help`).

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `DATABASE_URL` | yes | — | Postgres connection string |
| `ADMIN_PASSWORD` | yes | — | Password of the administrator, reset at every start |
| `JWT_SECRET` | yes | — | Secret signing the JWTs (HS256), at least 32 bytes; changing it signs everyone out |
| `ADMIN_USERNAME` | no | `admin` | Username of the administrator, created at start if missing |
| `BIND_ADDR` | no | `0.0.0.0:8080` | Address the HTTP server listens on |
| `DATABASE_MAX_CONNECTIONS` | no | `10` | Size of the database connection pool |
| `TOKEN_TTL_DAYS` | no | `30` | Days an issued JWT stays valid |
| `INVITATION_TTL_DAYS` | no | `7` | Days an invitation link stays valid |
| `COOKIE_INSECURE` | no | `false` | Drop the `Secure` attribute of the token cookie; set `true` only to serve plain HTTP |
| `LOG_FILTER` | no | `info` | `tracing` filter directive, e.g. `cinelist_api=debug`; an invalid one stops the API at start |
| `LOG_FORMAT` | no | `text` | Format of the logs, written to stderr: `text` or `json` |
| `PGSSLMODE`, `PGSSLROOTCERT` | no | — | Standard Postgres TLS settings, honoured by the database driver |

The web front takes one build-time variable, `VITE_LOG_LEVEL` (`debug`,
`info`, `warn` or `error`), which defaults to `debug` in development and
`warn` in a production build.

For development, [.cargo/config.toml](.cargo/config.toml) provides values
pointing at the `docker-compose` database. Variables already set in your
environment take precedence, and Cargo applies these values only to the
commands it runs.

### Usage

Start the database:

```sh
task db
```

Start the API on <http://localhost:8080>:

```sh
task run:api
```

In another terminal, start the web front on <http://localhost:5173>; it
forwards `/api` to the API:

```sh
task run:web
```

Sign in as `admin` with the `ADMIN_PASSWORD` from `.cargo/config.toml`, then
create users from the **Users** page and send them their invitation link.

The API reference is served by the API itself, at `/api/docs`, from the OpenAPI
document at `/api/openapi.json`. Signing in with `POST /api/v1/sessions` returns
a JWT, also set as a cookie; clients other than the browser send it as
`Authorization: Bearer <token>`.

### Deployment

The application ships as two images, `ghcr.io/leroyguillaume/cinelist-api` and
`ghcr.io/leroyguillaume/cinelist-web`, and a Helm chart published to
`oci://ghcr.io/leroyguillaume/charts/cinelist`. The chart needs the
[CloudNativePG](https://cloudnative-pg.io) operator for its database, unless
you point it at an existing one. Its values are documented in
[charts/cinelist/README.md](charts/cinelist/README.md).

Each image and the chart carry a signed attestation that this repository's
workflows built them. Check the version you are about to deploy with the
[GitHub CLI](https://cli.github.com); `cinelist-web` is checked the same way:

```sh
gh attestation verify oci://ghcr.io/leroyguillaume/cinelist-api:<version> --repo leroyguillaume/cinelist
```

```sh
gh attestation verify oci://ghcr.io/leroyguillaume/charts/cinelist:<version> --repo leroyguillaume/cinelist
```

Each [release](https://github.com/leroyguillaume/cinelist/releases) also holds
the attestation of both images as a file, to check them without GitHub's
attestation API:

```sh
gh release download v<version> --repo leroyguillaume/cinelist --pattern '*.sigstore.json'
```

```sh
gh attestation verify oci://ghcr.io/leroyguillaume/cinelist-api:<version> --bundle cinelist-<version>.sigstore.json --repo leroyguillaume/cinelist
```

Beside it, `cinelist-api-<version>.cdx.json` and
`cinelist-web-<version>.cdx.json` list the dependencies of each image
(CycloneDX).

Create the administrator's password and the JWT signing secret, then install
the chart; this example routes traffic with an HTTPRoute attached to an
existing Gateway:

```sh
kubectl create namespace cinelist
```

```sh
kubectl --namespace cinelist create secret generic cinelist-admin --from-literal=ADMIN_PASSWORD='<password>'
```

```sh
kubectl --namespace cinelist create secret generic cinelist-jwt --from-literal=JWT_SECRET="$(openssl rand -base64 48)"
```

```sh
helm install cinelist oci://ghcr.io/leroyguillaume/charts/cinelist --version 0.2.1 --namespace cinelist --set global.host=<hostname> --set api.admin.existingSecret.name=cinelist-admin --set api.jwt.existingSecret.name=cinelist-jwt --set httpRoute.enabled=true --set httpRoute.gateway.name=<gateway> --set httpRoute.gateway.namespace=<gateway-namespace>
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

Apache-2.0 — see [LICENSE](LICENSE).
