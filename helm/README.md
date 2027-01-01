# Krynon Helm chart

Helm chart that deploys Krynon on Kubernetes. The step-by-step installation guide is in [`docs/deployment.md`](../docs/deployment.md).

## What it creates

| Resource | Condition |
| -------- | --------- |
| Deployment, Service | Always |
| Ingress | `ingress.enabled` (default `true`) |
| ServiceAccount | `serviceAccount.create` |
| NetworkPolicy | `networkPolicy.enabled` |
| PostgreSQL (StatefulSet, Services, PVC) | `postgresql.enabled` (default `true`), from the Bitnami sub-chart |

## Main values

| Value | Default | Purpose |
| ----- | ------- | ------- |
| `image.repository` | `ghcr.io/holobion/krynon` | Container image. |
| `image.tag` | `latest` | Image tag. Falls back to `appVersion` when empty. Pin a version in production. |
| `imagePullSecrets` | `[ghcr-secret]` | Pull secrets. Use `[]` for the public image. |
| `replicaCount` | `1` | Number of application pods. |
| `ingress.className` | `traefik` | Ingress class. |
| `ingress.hosts` | two example hosts | Hostnames served by the Ingress. |
| `postgresql.enabled` | `true` | Deploy the bundled PostgreSQL. Set to `false` to use an external server. |
| `postgresql.auth.existingSecret` | unset | Secret with keys `postgres-password` and `password`, also read by the application. Recommended: the default password is a placeholder. |
| `postgresql.primary.persistence.size` | `5Gi` | Size of the database volume. |
| `externalDatabase.host`, `.port`, `.user`, `.database` | empty host, `5432`, `krynon`, `krynon_db` | External server, used when `postgresql.enabled` is `false`. |
| `externalDatabase.existingSecret` | `""` | Secret holding the password of the external server, under the key `externalDatabase.existingSecretPasswordKey` (`password`). |
| `networkPolicy.enabled` | `false` | Restrict pod traffic to ingress on the application port and egress to DNS and PostgreSQL. |
| `serviceAccount.create` | `false` | Create a dedicated ServiceAccount without a mounted API token. |
| `securityContext`, `podSecurityContext` | `{}` | Container and pod security settings. |

Every value is documented in [`values.yaml`](values.yaml).

## What the chart expects but does not create

- The Secret named in `postgresql.auth.existingSecret`, or in `externalDatabase.existingSecret` for an external server.
- An ingress controller matching `ingress.className`.

## Useful commands

Run them from the repository root.

```bash
helm dependency build ./helm
```

```bash
helm lint ./helm -f values-prod.yaml
```

```bash
helm template krynon ./helm -n krynon -f values-prod.yaml
```

To move to a newer PostgreSQL sub-chart, update the pinned version in `Chart.lock`:

```bash
helm dependency update ./helm
```

## Naming

Resource names derive from the release name. With the release `krynon`, the chart creates `krynon` and `krynon-postgresql`. Another release name changes every resource name, so keep it stable once the application is deployed.
