# Security policy

## Reporting a vulnerability

Report it privately, through
[GitHub's vulnerability reporting form](https://github.com/leroyguillaume/cinelist/security/advisories/new).
Only the maintainers and you can see the report. Never describe a
vulnerability in a public issue, pull request or discussion.

A useful report holds:

- the affected version: the image or chart version, or the commit;
- the steps to reproduce it;
- the impact as you see it.

## Supported versions

Fixes ship in a new release. Only the latest release of the application and
the latest release of the chart are supported.

## Scope

In scope, the code of this repository and what it publishes:

- the HTTP API: authentication, invitation tokens, access to another account's
  lists, input handling;
- the web front, its service worker included;
- the container images;
- the defaults of the Helm chart.

Out of scope:

- a vulnerability in a dependency that is already public upstream: report it
  there, and the fix comes in with the dependency update;
- a finding that needs an already compromised host, cluster or administrator
  account;
- scanner output with no path to exploitation.

## What happens next

Reports are handled on a best-effort basis:

1. A maintainer acknowledges the report in the draft advisory.
2. The report is assessed there, with you.
3. The fix is prepared in the advisory's private fork.
4. A release ships the fix.
5. The advisory is published, with a CVE requested through GitHub when the
   impact warrants one. It credits you unless you prefer otherwise.
