# Contributing

Bug reports and feature requests go to the
[issue tracker](https://github.com/leroyguillaume/cinelist/issues); a
vulnerability is reported privately, as [SECURITY.md](SECURITY.md) describes.
Changes come in as pull requests. The short version: install the tools below,
keep `task lint` and `task test` green.

## Development setup

Docker and mise are the only prerequisites, as in the
[README](README.md#prerequisites). mise installs the rest — toolchains, linters
and every binary the hooks call — at the versions pinned in
[mise.toml](mise.toml). From a fresh clone:

```sh
mise trust
```

```sh
mise install
```

```sh
task setup
```

`task setup` deploys the agent skills [pollen.yaml](pollen.yaml) declares,
then installs the web dependencies and the git hooks. With mise activated in
your shell, it also runs each time you enter the repository. To give agents
another skill, add it to `pollen.yaml`, never to `.claude/skills/` or
`.agents/skills/`: both are generated and ignored by git.

Cutting releases needs `cargo-edit` as well:

```sh
cargo install cargo-edit
```

The setup is good when `task lint` passes, and `task test` once the database
below is up. `task --list` shows the other commands.

## Running the tests

A new behaviour comes with a test, and a fix with a test that failed before it.

### API

The Rust tests need the `docker-compose` database; `.cargo/config.toml`
points them at it. Each integration test gets its own freshly migrated
database through `#[sqlx::test]`.

```sh
task db
```

```sh
task test:api
```

- Unit tests live next to the code they cover, most of them with the game
  rules in [api/src/domain.rs](api/src/domain.rs):

  ```sh
  task test:api -- --lib
  ```

- Integration tests drive the whole HTTP router against Postgres, in
  [api/tests/api.rs](api/tests/api.rs). One of them:

  ```sh
  task test:api -- --test api a_selection_runs_to_a_watched_film
  ```

### Web

The front's tests run with Vitest and Testing Library, in jsdom, with `fetch`
stubbed; they need nothing running.

```sh
task test:web
```

One file while iterating:

```sh
task test:web -- src/pages/SelectionPage.test.tsx
```

The service worker is off under `task run:web`, so it never serves stale
modules over hot reload. To try it — installing the app, opening it offline,
the update prompt after a rebuild — build the front and serve the output on
<http://localhost:4173>, which forwards `/api` to the API like the dev
server:

```sh
task build:web
```

```sh
npm --prefix web run preview
```

### Coverage

With the database up, both suites run again with their coverage measured:

```sh
task coverage
```

The summary is printed, and the HTML reports land in `target/llvm-cov/html/`
for the API and `web/coverage/` for the front. `task coverage:api` and
`task coverage:web` measure one of them.

## Pre-commit hooks

Hooks are defined in [.pre-commit-config.yaml](.pre-commit-config.yaml) and
must pass before a change is pushed. `--no-verify` and `SKIP=` are not the
fix: a red hook is a real finding. If a rule is genuinely wrong for this
repository, change its configuration in the same pull request and say why.

```sh
task lint
```

```sh
pre-commit run <hook-id> --all-files
```

A hook that rewrites files fails once and passes on the next run. These need
more than a re-run:

| Hook | Why it fails | Fix |
| --- | --- | --- |
| `sqlfluff-lint` | it reports without rewriting | `sqlfluff fix <file>` |
| `cargo-fmt` | it reports without rewriting | `cargo fmt --all` |
| `biome-check`, `tsc` | they run from `web/node_modules`; when it is missing, so are they | `task setup` |
| `zizmor` | a workflow breaks a security rule, such as an action not pinned to a SHA | the page linked in the finding |
| `no-co-authors` | the commit message has a co-author or "generated with" line; `task lint` skips this hook | reword the commit |

Trivy reads [.trivy/data/](.trivy/data) (registries trusted by KSV-0125) and
[.trivyignore.yaml](.trivyignore.yaml), where each check the chart does not
satisfy carries its reason.

## Continuous integration

| Workflow | Purpose | Reproduce locally |
| --- | --- | --- |
| [quality](.github/workflows/quality.yaml) | lint and test gate | `task lint`, `task test`, `task build:web` |
| [coverage](.github/workflows/coverage.yaml) | test coverage report, on the run's page with the HTML reports to download | `task coverage` |
| [build](.github/workflows/build.yaml) | image build and vulnerability scan | `docker build -f api/Dockerfile .`, `docker build -f web/Dockerfile .` |
| [security](.github/workflows/security.yaml) | vulnerability scan of the code and the latest images; its nightly run can fail with no change of yours | `trivy fs .` |
| [scorecard](.github/workflows/scorecard.yaml) | OpenSSF Scorecard grade of the supply-chain practices, behind the README badge | — |
| [renovate](.github/workflows/renovate.yaml) | dependency updates, daily | — (run it from the Actions tab with `dryRun`) |
| [release](.github/workflows/release.yaml) | image publish and GitHub release, with their attestations and SBOMs, from a `v*` tag | — |
| [chart](.github/workflows/chart.yaml) | chart publish and attestation, from a `chart-*` tag | `helm package charts/cinelist` |

`quality` and `security` must be green to merge; `build` only runs when its
inputs change, so it is not a required check, and `coverage` reports without
gating. CodeQL also analyses every pull request, through GitHub's default setup
rather than a workflow file; it is not required either, but its alerts are
fixed like any other finding. Fixable high and critical vulnerabilities fail
`build` and `security`; the rest is reported without blocking. The publishing
jobs use only the workflow's own `GITHUB_TOKEN`, with `packages: write` to push
to GHCR and `id-token: write` to sign the attestations.

Every published image and chart gets a provenance attestation, stored on GitHub
and pushed to GHCR beside it. Each image also gets an attested CycloneDX SBOM,
generated from its lockfile (`Cargo.lock` or `web/package-lock.json`): scanning
the image finds nothing, since it holds a static binary and bundled assets. The
web image's SBOM therefore does not list `static-web-server`, copied from the
image [web/Dockerfile](web/Dockerfile) names. The chart has no dependency, hence
no SBOM. The [README](README.md#deployment) shows how to verify the
attestations.

Renovate opens the dependency updates, security fixes included, from
[renovate.json](renovate.json); its pull requests carry the `renovate` label
and are read and merged by hand. It needs a `RENOVATE_TOKEN` secret, because a
pull request opened with `GITHUB_TOKEN` triggers no workflow. After changing
`renovate.json` or a file it reads, run the workflow with `dryRun` and
`logLevel: debug`: the log is the only place that lists the pins it skipped.

## Submitting a change

- Commit subjects are imperative and lowercase, with an optional `area:`
  prefix; follow `git log --oneline`.
- A pull request keeps CI green and updates the documentation it affects in
  the same change.
- Label it `feature`, `fix`, `security`, `performance`, `deprecation`,
  `documentation`, `dependencies` or `chore`, plus `breaking` when it breaks
  something, so it lands in the right section of the release notes
  ([.github/release.yaml](.github/release.yaml)).

## Releasing

`task release` is the only supported way to cut a release, from an up-to-date
`main` with a clean tree. It runs [scripts/release.sh](scripts/release.sh),
which writes the version, commits, tags, and asks before pushing; the pushed
tag is what publishes, through the [release](.github/workflows/release.yaml) or
[chart](.github/workflows/chart.yaml) workflow. Both refuse a tag that
disagrees with the committed version.

The release commit goes straight to `main`, without a pull request. The branch
ruleset only lets repository admins do that, so only an admin can release.

The application — both images — is tagged `vX.Y.Z`:

```sh
task release -- app --minor
```

The chart has its own version, tagged `chart-X.Y.Z`, and deploys the latest
application release unless `--app-version` names another:

```sh
task release -- chart --patch
```

`--major`, `--minor` and `--patch` increment the committed version. An explicit
version replaces them, and is the only way to cut a prerelease or to leave one:

```sh
task release -- app 1.2.0-rc1
```

`--dry-run` shows what would happen without changing anything:

```sh
task release -- app --minor --dry-run
```
