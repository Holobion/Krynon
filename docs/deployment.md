# Deployment

Krynon ships as a single container image plus a PostgreSQL database. This guide covers two ways to run it on your own infrastructure:

- [Docker Compose](#option-a-docker-compose): one machine, the simplest setup.
- [Kubernetes with Helm](#option-b-kubernetes-with-helm): the chart in [`helm/`](../helm).

## What the application needs

| Item | Details |
| ---- | ------- |
| Container image | `ghcr.io/holobion/krynon` (public). Tags: `latest`, the `Cargo.toml` version (for example `0.1.4`) and `sha-<short>`. |
| PostgreSQL | Any reachable PostgreSQL server. Compose and the Helm chart both start one for you. |
| `POSTGRES_HOST` | Required. Host name of the PostgreSQL server. |
| `POSTGRES_PORT` | Optional. Port of the PostgreSQL server. Defaults to `5432`. |
| `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | Required. Credentials and database name. The password can contain any character. |
| `PORT` | Optional. Listening port inside the container. Defaults to `8080`. |
| `IP` | Optional. Listening address inside the container. Defaults to `0.0.0.0`. |

Compose and the Helm chart set the `POSTGRES_*` variables of the application for you.

> **Upgrading from `0.1.4` or earlier:** the application no longer reads `DATABASE_URL`. Set the `POSTGRES_*` variables instead. With the Helm chart, remove `existingSecret` and `secrets` from your values file: they are no longer used, and the Secret that held `DATABASE_URL` can be deleted once the new version runs.

Database migrations run automatically when the application starts. Never edit a migration file that has already been applied: the application refuses to start with a `VersionMismatch` error because the stored checksum no longer matches.

Pin an explicit version tag (for example `0.1.4`) instead of `latest` for anything you care about, so that a restart never changes the running version.

## Option A: Docker Compose

Requirements: Docker with the Compose plugin.

1. Create the environment file and set your own credentials:

   ```bash
   cp .env.example .env
   ```

   | Variable | Purpose |
   | -------- | ------- |
   | `POSTGRES_USER`, `POSTGRES_PASSWORD`, `POSTGRES_DB` | Database credentials. Replace the example password. |
   | `APP_PORT` | Host port for the application. Defaults to `8080`. |
   | `ADMINER_PORT` | Host port for the Adminer database UI. Defaults to `8081`. |

2. Build and start the stack in the background:

   ```bash
   docker compose up -d --build
   ```

   The first build compiles the Rust server and the WebAssembly client and takes several minutes.

3. Open `http://localhost:8080` (or your `APP_PORT`) and follow the logs if needed:

   ```bash
   docker compose logs -f app
   ```

### Hardening the Compose setup

`docker-compose.yml` is convenient but publishes more than a production host needs:

- PostgreSQL is published on host port `5433`, and Adminer on `8081`. Remove the `ports` entry of `postgres`, and either remove the `adminer` service or bind it to the loopback interface (`"127.0.0.1:8081:8080"`).
- Put a reverse proxy with HTTPS in front of the application. The container serves plain HTTP.

### Using the published image instead of building

To skip the local build, replace the `build:` section of the `app` service with:

```yaml
image: ghcr.io/holobion/krynon:0.1.4
```

### Updating and removing

```bash
git pull
docker compose up -d --build
```

```bash
docker compose down
```

`docker compose down` keeps the database. Adding `-v` also deletes the `pgdata` volume, and with it all data.

## Option B: Kubernetes with Helm

Requirements: a Kubernetes cluster, [Helm](https://helm.sh/docs/intro/install/) 3 and an ingress controller. The chart defaults to the `traefik` ingress class and to the hosts `krynon.home.vivelis.eu` and `krynon.vivelis.eu`: override `ingress.className` and `ingress.hosts` for your environment.

The chart installs the application, a Service and an Ingress, and by default a PostgreSQL StatefulSet through the Bitnami sub-chart. See [`helm/README.md`](../helm/README.md) for the full list of values.

### 1. Download the PostgreSQL sub-chart

```bash
helm dependency build ./helm
```

This reads `helm/Chart.lock` and downloads the exact sub-chart version it pins into `helm/charts/`.

### 2. Create the namespace and the Secret

Create the Secret before installing so that no password ends up in a values file, a shell history or Git.

```bash
kubectl create namespace krynon
```

One Secret is enough: PostgreSQL and the application both read it. `postgres-password` is the password of the PostgreSQL administrator, `password` is the one of the `krynon` user:

```bash
kubectl create secret generic krynon-postgresql -n krynon \
  --from-literal=postgres-password='<admin password>' \
  --from-literal=password='<password>'
```

### 3. Write your values file

Create `values-prod.yaml` with only what differs from the defaults in `helm/values.yaml`:

```yaml
image:
  tag: "0.1.4"
  pullPolicy: IfNotPresent

imagePullSecrets: []

ingress:
  className: "traefik"
  hosts:
    - host: krynon.example.com
      paths:
        - path: /
          pathType: Prefix

postgresql:
  auth:
    existingSecret: "krynon-postgresql"
  primary:
    persistence:
      size: 5Gi
```

`imagePullSecrets: []` is correct because the image is public. The chart default lists a `ghcr-secret`, which only matters if you mirror the image to a private registry.

### 4. Install

```bash
helm upgrade --install krynon ./helm -n krynon -f values-prod.yaml
```

Check the result:

```bash
kubectl get pods,ingress -n krynon
```

The application pod becomes `Ready` once it has connected to PostgreSQL and applied the migrations.

### Trying it out without a Secret

For a quick test only, let the chart create the Secret itself. The password then appears in your shell history, so do not use this for a real deployment:

```bash
helm upgrade --install krynon ./helm -n krynon --create-namespace \
  --set postgresql.auth.password=changeme
```

### Using an existing PostgreSQL server

Create a Secret with the password of your database user:

```bash
kubectl create secret generic krynon-database -n krynon --from-literal=password='<password>'
```

Then disable the bundled database and describe your server in the values file:

```yaml
postgresql:
  enabled: false

externalDatabase:
  host: db.example.com
  port: 5432
  user: krynon
  database: krynon_db
  existingSecret: krynon-database
```

### Upgrading and uninstalling

Change the image tag in your values file, then rerun the `helm upgrade --install` command. The pod restarts and applies any new migrations.

```bash
helm uninstall krynon -n krynon
```

Uninstalling keeps the PostgreSQL volume claim, so your data survives. Delete it explicitly with `kubectl delete pvc -n krynon data-krynon-postgresql-0` only when you want to lose the data.

### Using it with Argo CD

The chart is a plain Helm chart, so Argo CD can deploy it directly with `path: helm` as the source and your own values file as a second source. Keep the Application name equal to the release name used by your resources, because resource names are derived from it.

## Troubleshooting

| Symptom | Likely cause |
| ------- | ------------ |
| Pod in `CreateContainerConfigError` | The Secret named in `postgresql.auth.existingSecret` or `externalDatabase.existingSecret` does not exist in the namespace, or lacks the `password` key. |
| Pages fail and the logs show `Invalid database configuration` | A `POSTGRES_*` variable is missing or not valid. The message names it. |
| Pod restarts with a connection error | Wrong host, user or password, or PostgreSQL is not ready yet. |
| Pod restarts with `VersionMismatch` | A migration file that was already applied has been modified. |
| `helm dependency build` fails | The PostgreSQL sub-chart cannot be downloaded. Check your network access to `charts.bitnami.com` and `registry-1.docker.io`. |
| `pending` Ingress address | No ingress controller matches `ingress.className`. |
