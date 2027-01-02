# Contributing to Krynon

Thank you for helping with Krynon. This guide explains how to propose a change, how to write commit messages, and how a release happens.

## Set up your environment

Follow [Getting Started in the README](README.md#getting-started). To check your change locally, run the same commands as the CI:

```bash
cargo build
```

```bash
cargo test
```

If you change the Helm chart, also run:

```bash
helm lint ./helm
```

## Workflow

1. Create a branch from `main`, named `<type>/<short-description>` (for example `fix/ranking-weights`).
2. Make small, focused commits that follow the [commit convention](#commit-convention).
3. Open a pull request against `main`. The [CI](docs/ci.md) builds the project, runs the tests and builds the Docker image without publishing it.
4. Merge with **squash and merge**. The pull request title becomes the single commit that appears in the changelog, so it must follow the commit convention. The `PR title` check fails when it does not.

Every change reaches `main` through a pull request. Nobody pushes to `main` directly.

## Commit convention

Commits follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/). The release tooling reads them to compute the next version and to write the changelog, so the format is not optional.

AI agents follow the same convention. Their instructions in [`AGENTS.md`](AGENTS.md) and [`AI_INSTRUCTIONS.md`](AI_INSTRUCTIONS.md) point to this section.

```txt
<type>(<optional scope>): <description>

<optional body>

<optional footer>
```

### Types

| Type | Use it for | Changelog section |
| ---- | ---------- | ----------------- |
| `feat` | A new feature for users | Features |
| `fix` | A bug fix | Bug Fixes |
| `perf` | A change that improves performance | Performance Improvements |
| `revert` | Reverting an earlier commit | Reverts |
| `docs` | Documentation only | hidden |
| `style` | Formatting, no change in behaviour | hidden |
| `refactor` | Code change that neither fixes a bug nor adds a feature | hidden |
| `test` | Adding or fixing tests | hidden |
| `build` | Build system, Dockerfile, dependencies | hidden |
| `ci` | GitHub Actions workflows and release configuration | hidden |
| `chore` | Anything else that does not touch the application | hidden |

### Rules

- Write the description in the imperative mood, in lowercase, without a trailing period: `fix: keep criterion weights when sorting`.
- Keep the first line under 72 characters.
- Use the scope to name the area: `feat(ranking): ...`, `fix(helm): ...`, `docs(deployment): ...`.
- Explain the *why* in the body when the change is not obvious. Wrap lines at 80 characters.

### Breaking changes

Add `!` after the type or scope, and describe the break in a footer:

```txt
feat(api)!: rename the criteria endpoint

BREAKING CHANGE: /criteria is now /v2/criteria.
```

### Examples

```txt
feat: let users reorder criteria by drag and drop
fix(db): apply migrations before opening the connection pool
docs: explain how to use an external PostgreSQL server
ci: build the Docker image only on releases
```

## How a release happens

Releases are automated with [release-please](https://github.com/googleapis/release-please). Nobody edits the version by hand.

1. Commits land on `main`.
2. A bot keeps a **Release PR** open. It lists the changes since the last release and contains the next version in `Cargo.toml`, `Cargo.lock`, `helm/Chart.yaml` (`appVersion`) and `CHANGELOG.md`.
3. A maintainer merges the Release PR when the project is ready to ship.
4. The merge creates the Git tag (`v0.1.5`) and the GitHub Release, and builds and publishes the Docker image `ghcr.io/holobion/krynon:0.1.5`.

While the project is below `1.0.0`, a breaking change raises the minor version (`0.1.5` to `0.2.0`) and other changes raise the patch version (`0.1.4` to `0.1.5`).

Force a specific version by adding a `Release-As: 0.2.0` footer to a commit message.

The CI and the release configuration are described in [`docs/ci.md`](docs/ci.md).

## Helm chart changes

`appVersion` follows the application automatically. The chart `version` in `helm/Chart.yaml` does not: raise it by hand when you change the chart templates or default values, and describe the change in the commit (`fix(helm): ...`). See [`helm/README.md`](helm/README.md).

## End-to-end tests

The tests in `tests/` need a PostgreSQL server, so `cargo test` skips them. Each test creates its own database and deletes it when it succeeds. Start a temporary server, then run them:

```bash
docker run --rm -d --name krynon-test -e POSTGRES_USER=krynon -e POSTGRES_PASSWORD=krynon_test -p 5434:5432 postgres:16-alpine
```

```bash
POSTGRES_HOST=localhost POSTGRES_PORT=5434 POSTGRES_USER=krynon POSTGRES_PASSWORD=krynon_test cargo test --no-default-features --features server --test creation -- --ignored
```

```bash
docker stop krynon-test
```

## Pull request checklist

- The title follows the commit convention (the `PR title` check verifies it).
- `cargo build` and `cargo test` pass.
- `helm lint ./helm` passes when the chart changed.
- The documentation is updated when the behaviour changes.
