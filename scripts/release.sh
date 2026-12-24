#!/usr/bin/env bash
# Cuts a release: bumps the version in the repository, commits, tags, and asks
# before pushing. Pushing the tag is what makes CI publish.
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: scripts/release.sh app   (<version> | --major | --minor | --patch) [--dry-run]
       scripts/release.sh chart (<version> | --major | --minor | --patch)
                                [--app-version <version>] [--dry-run]

Releases the application (tag vX.Y.Z: API and web images) or the Helm chart
(tag chart-X.Y.Z), which versions on its own.

Options:
  --major, --minor, --patch
                           increment the committed version; a prerelease takes
                           an explicit version instead
  --app-version <version>  application version the chart deploys
                           (default: the latest v* tag)
  --dry-run                show what would change, change nothing
  -h, --help               show this help

Examples:
  scripts/release.sh app --minor
  scripts/release.sh app 1.2.0-rc1
  scripts/release.sh chart --patch
  scripts/release.sh chart 0.3.1 --app-version 1.1.0
  scripts/release.sh app --patch --dry-run
USAGE
}

die() {
  echo "error: $*" >&2
  exit 1
}

usage_error() {
  echo "error: $*" >&2
  echo >&2
  usage >&2
  exit 1
}

case "${1:-}" in
  app) chart=false ;;
  chart) chart=true ;;
  -h | --help)
    usage
    exit 0
    ;;
  "") usage_error "name what to release: app or chart" ;;
  *) usage_error "the first argument is app or chart, not $1" ;;
esac
shift

dry_run=false
app_version=""
target=""
while [ $# -gt 0 ]; do
  case "$1" in
    --dry-run) dry_run=true ;;
    --app-version)
      $chart || usage_error "--app-version only applies to chart"
      [ -n "${2:-}" ] || usage_error "--app-version needs a value"
      app_version="$2"
      shift
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    --major | --minor | --patch | [!-]*)
      [ -z "$target" ] || usage_error "give one version or one of --major, --minor, --patch, not both ${target} and $1"
      target="$1"
      ;;
    *) usage_error "unknown argument '$1'" ;;
  esac
  shift
done

semver='^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(-[0-9A-Za-z.-]+)?$'
case "$target" in
  "") usage_error "a version, --major, --minor or --patch is required" ;;
  --*) ;;
  *) [[ "$target" =~ $semver ]] || usage_error "${target} is not a semantic version (X.Y.Z)" ;;
esac
[ -z "$app_version" ] || [[ "$app_version" =~ $semver ]] \
  || usage_error "${app_version} is not a semantic version (X.Y.Z)"

cd "$(git rev-parse --show-toplevel)"
git rev-parse --quiet --verify HEAD > /dev/null || die "the repository has no commit yet"

branch="$(git rev-parse --abbrev-ref HEAD)"
default_branch="$(git symbolic-ref --quiet --short refs/remotes/origin/HEAD || true)"
default_branch="${default_branch#origin/}"
default_branch="${default_branch:-main}"
[ "$branch" = "$default_branch" ] || die "releases are cut from ${default_branch}, not ${branch}"
[ -z "$(git status --porcelain)" ] || die "the working tree is not clean; commit or stash first"
git fetch --quiet --tags origin "$branch"
behind="$(git rev-list --count "HEAD..origin/${branch}")"
[ "$behind" -eq 0 ] || die "${branch} is ${behind} commit(s) behind origin; pull first"

chart_file=charts/cinelist/Chart.yaml
if $chart; then
  artefact=chart
  current="$(sed -n 's/^version: *//p' "$chart_file")"
else
  artefact=app
  current="$(sed -n 's/^version = "\(.*\)"$/\1/p' api/Cargo.toml)"
fi

case "$target" in
  --*)
    [[ "$current" =~ $semver ]] || die "the committed ${artefact} version, '${current}', is not a semantic version"
    major="${BASH_REMATCH[1]}"
    minor="${BASH_REMATCH[2]}"
    patch="${BASH_REMATCH[3]}"
    [ -z "${BASH_REMATCH[4]}" ] || die "${current} is a prerelease; give the version explicitly instead of ${target}"
    case "$target" in
      --major) version="$((major + 1)).0.0" ;;
      --minor) version="${major}.$((minor + 1)).0" ;;
      --patch) version="${major}.${minor}.$((patch + 1))" ;;
    esac
    ;;
  *) version="$target" ;;
esac

if $chart; then
  tag="chart-${version}"
  if [ -z "$app_version" ]; then
    # Without the suffix setting, git sorts 1.4.0-rc1 above 1.4.0.
    latest="$(git -c versionsort.suffix=- tag --list 'v*' --sort=-version:refname | head -n 1)"
    [ -n "$latest" ] || die "no application release (v*) exists yet; pass --app-version"
    app_version="${latest#v}"
  fi
  git rev-parse --quiet --verify "refs/tags/v${app_version}" > /dev/null \
    || die "v${app_version} is not a released application version"
  subject="chart: release ${version}"
else
  tag="v${version}"
  subject="release ${version}"
fi
! git rev-parse --quiet --verify "refs/tags/${tag}" > /dev/null || die "tag ${tag} already exists"

if $dry_run; then
  echo "artefact:        ${artefact}"
  echo "current version: ${current}"
  echo "target version:  ${version}"
  $chart && echo "app version:     ${app_version}"
  echo "commit:          ${subject}"
  echo "tag:             ${tag}"
  exit 0
fi

if $chart; then
  sed -i.bak -e "s/^version: .*/version: ${version}/" -e "s/^appVersion: .*/appVersion: \"${app_version}\"/" "$chart_file"
  rm "${chart_file}.bak"
  helm-docs --chart-search-root charts
  git add charts/cinelist
  if [ "${version#*-}" = "$version" ]; then
    sed -i.bak -e "s|\(/charts/cinelist --version \)[^ ]*|\1${version}|" README.md
    rm README.md.bak
    git add README.md
  fi
elif [ "$current" != "$version" ]; then
  command -v cargo-set-version > /dev/null || die "cargo set-version is missing: cargo install cargo-edit"
  cargo set-version --workspace "$version"
  npm --prefix web version "$version" --no-git-tag-version > /dev/null
  git add Cargo.lock api/Cargo.toml healthcheck/Cargo.toml web/package.json web/package-lock.json
fi
# The first release ships the version the repository was created with: there is
# nothing to commit, and the tag goes on HEAD.
if git diff --cached --quiet; then
  git tag --annotate "$tag" --message "$subject"
  echo "${version} is already committed; tagged HEAD ${tag}"
else
  git commit --quiet --message "$subject"
  git tag --annotate "$tag" --message "$subject"
  echo "committed \"${subject}\" and tagged ${tag}"
fi

push_command="git push --atomic origin ${branch} ${tag}"
if [ -t 0 ]; then
  printf 'push %s and %s to origin? this publishes the release. [y/N] ' "$branch" "$tag"
  read -r reply
else
  reply=""
fi
case "$reply" in
  y | Y | yes)
    $push_command
    ;;
  *)
    echo "not pushed. publish later with: ${push_command}"
    ;;
esac
