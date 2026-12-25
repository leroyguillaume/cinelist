# cinelist

![Version: 0.2.1](https://img.shields.io/badge/Version-0.2.1-informational?style=flat-square) ![Type: application](https://img.shields.io/badge/Type-application-informational?style=flat-square) ![AppVersion: 0.2.1](https://img.shields.io/badge/AppVersion-0.2.1-informational?style=flat-square)

Film lists and the elimination rounds that pick what to watch next.

Deploys the CineList API and web front, a CloudNativePG cluster for the
database, and an Ingress or an HTTPRoute sending `/api` to the API and the rest
to the front. How to install it is in the
[project README](../../README.md#deployment).

## Values

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| api | object | the keys below | The HTTP API, served under `/api`. |
| api.admin | object | `{"existingSecret":{"key":"ADMIN_PASSWORD","name":null},"password":null,"username":"admin"}` | Administrator account. |
| api.admin.existingSecret | object | `{"key":"ADMIN_PASSWORD","name":null}` | Pre-existing Secret to read the administrator password from, instead of generating one. |
| api.admin.existingSecret.key | string | `"ADMIN_PASSWORD"` | Key of that Secret holding the password. |
| api.admin.existingSecret.name | string | `nil` | Name of a pre-existing Secret holding the administrator password. Set → takes precedence over `password`. |
| api.admin.password | string | `nil` | Password of the administrator, stored in a generated Secret. Required unless `existingSecret.name` is set. |
| api.admin.username | string | `"admin"` | Username of the administrator, created or updated at startup. |
| api.caCerts | object | `{"existing":{"key":"ca-certificates.crt","kind":"ConfigMap","name":null},"inline":null}` | Extra CA certificates trusted for the TLS connection to an external Postgres (read through `PGSSLROOTCERT`). The CloudNativePG cluster's CA is trusted on its own. |
| api.caCerts.existing | object | `{"key":"ca-certificates.crt","kind":"ConfigMap","name":null}` | Mount the PEM bundle from a resource you already manage, instead of `inline`. Takes precedence over `inline` when `name` is set. |
| api.caCerts.existing.key | string | `"ca-certificates.crt"` | Key in the resource holding the PEM bundle (also the mounted file name). |
| api.caCerts.existing.kind | string | `"ConfigMap"` | Kind of the resource: `ConfigMap` or `Secret`. |
| api.caCerts.existing.name | string | `nil` | Name of the resource. Set → mounts from it instead of generating a Secret from `inline`. |
| api.caCerts.inline | string | `nil` | Inline PEM bundle. Stored in a Secret and mounted. Ignored when `existing.name` is set. |
| api.cookieInsecure | bool | `false` | Drop the `Secure` attribute of the session cookie. Enable only when the site is served over plain HTTP. |
| api.database | object | `{"existingSecret":{"key":"DATABASE_URL","name":null},"maxConnections":10,"url":null}` | Connection to Postgres. |
| api.database.existingSecret | object | `{"key":"DATABASE_URL","name":null}` | Pre-existing Secret to read the connection string from, instead of generating one. |
| api.database.existingSecret.key | string | `"DATABASE_URL"` | Key of that Secret holding the connection string. |
| api.database.existingSecret.name | string | `nil` | Name of a pre-existing Secret holding the connection string. Set → takes precedence over `url`. |
| api.database.maxConnections | int | `10` | Largest number of pooled database connections per pod. |
| api.database.url | string | `nil` | Postgres connection string, stored in a generated Secret. Ignored when `postgres.enabled` is true or `existingSecret.name` is set. |
| api.image | object | `{"repository":"leroyguillaume/cinelist-api"}` | Image of the component. |
| api.image.repository | string | `"leroyguillaume/cinelist-api"` | Image repository. |
| api.invitationTtlDays | int | `7` | Days an invitation link stays valid. |
| api.jwt | object | `{"existingSecret":{"key":"JWT_SECRET","name":null},"secret":null}` | Signing of the session tokens. |
| api.jwt.existingSecret | object | `{"key":"JWT_SECRET","name":null}` | Pre-existing Secret to read the JWT signing secret from, instead of generating one. |
| api.jwt.existingSecret.key | string | `"JWT_SECRET"` | Key of that Secret holding the signing secret. |
| api.jwt.existingSecret.name | string | `nil` | Name of a pre-existing Secret holding the JWT signing secret. Set → takes precedence over `secret`. |
| api.jwt.secret | string | `nil` | Secret signing the JWTs, at least 32 bytes, stored in a generated Secret. Required unless `existingSecret.name` is set. Changing it signs everyone out. |
| api.logging | object | `{"filter":"info","format":"text"}` | Logs of the API, written to stderr. |
| api.logging.filter | string | `"info"` | `tracing` filter directive (e.g. `info`, `cinelist_api=debug`). |
| api.logging.format | string | `"text"` | Format of the logs: `text`, or `json` for a pipeline that parses it. |
| api.resources | object | `{"limits":{"ephemeral-storage":"64Mi","memory":"128Mi"},"requests":{"cpu":"20m","ephemeral-storage":"16Mi","memory":"32Mi"}}` | Resources of the API container. |
| api.resources.limits | object | `{"ephemeral-storage":"64Mi","memory":"128Mi"}` | Most the container can use. CPU is left unlimited on purpose: a limit throttles it. |
| api.resources.limits.ephemeral-storage | string | `"64Mi"` | Ephemeral storage limit. |
| api.resources.limits.memory | string | `"128Mi"` | Memory limit. |
| api.resources.requests | object | `{"cpu":"20m","ephemeral-storage":"16Mi","memory":"32Mi"}` | Resources reserved for the container. |
| api.resources.requests.cpu | string | `"20m"` | CPU request. |
| api.resources.requests.ephemeral-storage | string | `"16Mi"` | Ephemeral storage request. |
| api.resources.requests.memory | string | `"32Mi"` | Memory request. |
| api.tokenTtlDays | int | `30` | Days an issued JWT stays valid. |
| global | object | the keys below | Values shared by the `api` and `web` components. Any key set again in a component block overrides it for that component; a list replaces the shared one. |
| global.affinity | object | `{}` | Affinity of every pod. |
| global.extraEnv | list | `[]` | Extra environment variables of every container. |
| global.extraVolumeMounts | list | `[]` | Extra volume mounts of every container. |
| global.extraVolumes | list | `[]` | Extra volumes of every pod. |
| global.host | string | `nil` | Hostname the Ingress and the HTTPRoute answer on. |
| global.image | object | `{"pullPolicy":"IfNotPresent","registry":"ghcr.io","tag":null}` | Where the images come from and when they are pulled. |
| global.image.pullPolicy | string | `"IfNotPresent"` | Image pull policy. |
| global.image.registry | string | `"ghcr.io"` | Registry the images are pulled from. |
| global.image.tag | string | `nil` | Tag of the images. Defaults to the chart's `appVersion`. |
| global.imagePullSecrets | list | `[]` | Secrets used to pull the images. |
| global.nodeSelector | object | `{}` | Node selector of every pod. |
| global.podAnnotations | object | `{}` | Annotations added to every pod. |
| global.podSecurityContext | object | `{"fsGroup":65532,"runAsGroup":65532,"runAsNonRoot":true,"runAsUser":65532,"seccompProfile":{"type":"RuntimeDefault"}}` | Pod-level security context of every workload. |
| global.podSecurityContext.fsGroup | int | `65532` | Group owning mounted volumes. |
| global.podSecurityContext.runAsGroup | int | `65532` | Group the containers run as. |
| global.podSecurityContext.runAsNonRoot | bool | `true` | Run every container as a non-root user. |
| global.podSecurityContext.runAsUser | int | `65532` | User the containers run as; matches the images' `USER`. |
| global.podSecurityContext.seccompProfile | object | `{"type":"RuntimeDefault"}` | Seccomp profile of the pods. |
| global.podSecurityContext.seccompProfile.type | string | `"RuntimeDefault"` | Seccomp profile type. |
| global.replicaCount | int | `1` | Number of pods of each component. |
| global.revisionHistoryLimit | int | `3` | Number of old ReplicaSets each Deployment keeps for rollback. `0` keeps none. |
| global.securityContext | object | `{"allowPrivilegeEscalation":false,"capabilities":{"drop":["ALL"]},"readOnlyRootFilesystem":true}` | Container-level security context of every workload. |
| global.securityContext.allowPrivilegeEscalation | bool | `false` | Forbid privilege escalation. |
| global.securityContext.capabilities | object | `{"drop":["ALL"]}` | Linux capabilities. |
| global.securityContext.capabilities.drop | list | `["ALL"]` | Capabilities dropped from every container. |
| global.securityContext.readOnlyRootFilesystem | bool | `true` | Mount the root filesystem read-only; neither server writes to disk. |
| global.service | object | `{"port":8080}` | Service in front of each component. |
| global.service.port | int | `8080` | Port of the Service. |
| global.tolerations | list | `[]` | Tolerations of every pod. |
| httpRoute | object | the keys below | An HTTPRoute (Gateway API) sending `/api` to the API and everything else to the web front. |
| httpRoute.annotations | object | `{}` | Annotations of the HTTPRoute. |
| httpRoute.enabled | bool | `false` | Create the HTTPRoute. |
| httpRoute.gateway | object | `{"name":null,"namespace":null,"sectionName":null}` | Existing Gateway the route attaches to. |
| httpRoute.gateway.name | string | `nil` | Name of the existing Gateway to attach to. Required when enabled. |
| httpRoute.gateway.namespace | string | `nil` | Namespace of that Gateway. Defaults to the release namespace. |
| httpRoute.gateway.sectionName | string | `nil` | Listener of that Gateway to attach to. |
| ingress | object | the keys below | An Ingress sending `/api` to the API and everything else to the web front. |
| ingress.annotations | object | `{}` | Annotations of the Ingress. |
| ingress.className | string | `nil` | Ingress class. |
| ingress.enabled | bool | `false` | Create the Ingress. |
| ingress.tls | object | `{"secretName":null}` | TLS termination. |
| ingress.tls.secretName | string | `nil` | Secret holding the TLS certificate of `host`. Unset → no TLS section. |
| postgres | object | the keys below | A CloudNativePG cluster holding the database. Needs the CloudNativePG operator. |
| postgres.enabled | bool | `true` | Create the cluster. Disable to use `api.database` instead. |
| postgres.imageName | string | `nil` | Postgres image. Defaults to the operator's. |
| postgres.instances | int | `1` | Number of Postgres instances. |
| postgres.resources | object | `{"limits":{"ephemeral-storage":"256Mi","memory":"512Mi"},"requests":{"cpu":"50m","ephemeral-storage":"64Mi","memory":"256Mi"}}` | Resources of each Postgres instance. |
| postgres.resources.limits | object | `{"ephemeral-storage":"256Mi","memory":"512Mi"}` | Most the container can use. CPU is left unlimited on purpose: a limit throttles it. |
| postgres.resources.limits.ephemeral-storage | string | `"256Mi"` | Ephemeral storage limit. |
| postgres.resources.limits.memory | string | `"512Mi"` | Memory limit. |
| postgres.resources.requests | object | `{"cpu":"50m","ephemeral-storage":"64Mi","memory":"256Mi"}` | Resources reserved for the container. |
| postgres.resources.requests.cpu | string | `"50m"` | CPU request. |
| postgres.resources.requests.ephemeral-storage | string | `"64Mi"` | Ephemeral storage request. |
| postgres.resources.requests.memory | string | `"256Mi"` | Memory request. |
| postgres.storage | object | `{"size":"1Gi","storageClass":null}` | Volume of each instance. |
| postgres.storage.size | string | `"1Gi"` | Size of each instance's volume. |
| postgres.storage.storageClass | string | `nil` | Storage class of the volumes. Defaults to the cluster's. |
| web | object | the keys below | The web front: static files served on `/`. |
| web.image | object | `{"repository":"leroyguillaume/cinelist-web"}` | Image of the component. |
| web.image.repository | string | `"leroyguillaume/cinelist-web"` | Image repository. |
| web.resources | object | `{"limits":{"ephemeral-storage":"64Mi","memory":"64Mi"},"requests":{"cpu":"10m","ephemeral-storage":"16Mi","memory":"16Mi"}}` | Resources of the web container. |
| web.resources.limits | object | `{"ephemeral-storage":"64Mi","memory":"64Mi"}` | Most the container can use. CPU is left unlimited on purpose: a limit throttles it. |
| web.resources.limits.ephemeral-storage | string | `"64Mi"` | Ephemeral storage limit. |
| web.resources.limits.memory | string | `"64Mi"` | Memory limit. |
| web.resources.requests | object | `{"cpu":"10m","ephemeral-storage":"16Mi","memory":"16Mi"}` | Resources reserved for the container. |
| web.resources.requests.cpu | string | `"10m"` | CPU request. |
| web.resources.requests.ephemeral-storage | string | `"16Mi"` | Ephemeral storage request. |
| web.resources.requests.memory | string | `"16Mi"` | Memory request. |
