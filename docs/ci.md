# Continuous integration and releases

Krynon uses GitHub Actions to check every change and to publish releases. Each automation is a **workflow**: a YAML file in [`.github/workflows/`](../.github/workflows). GitHub only reads workflows from that folder.

This page goes through the five workflow files, explains why each one exists and what its jobs do. The rules for writing commits are in [`CONTRIBUTING.md`](../CONTRIBUTING.md).

## At a glance

| File | Question it answers | Runs |
| ---- | ------------------- | ---- |
| [`rust.yml`](../.github/workflows/rust.yml) | Does the application still compile and pass its tests? | Every pull request, and again after each merge into `main` |
| [`helm.yml`](../.github/workflows/helm.yml) | Is the Helm chart still valid? | Only when a file in `helm/` changes |
| [`pr-title.yml`](../.github/workflows/pr-title.yml) | Does the pull request title follow the commit convention? | Every pull request, when it is opened or its title changes |
| [`docker.yml`](../.github/workflows/docker.yml) | How is the Docker image built and published? | On pull requests, on releases, or by hand |
| [`release.yml`](../.github/workflows/release.yml) | When and how do we cut a new version? | Each time a pull request is merged into `main` |

## `rust.yml`: check the code

**Why:** catch a broken build or a failing test before it reaches `main`.

**Job `build`:** compiles the project with `cargo build`, then runs `cargo test`.

## `helm.yml`: check the chart

**Why:** a mistake in the chart only shows up when someone deploys it. This workflow finds it earlier. It is skipped for changes that do not touch `helm/`.

**Job `lint`:**
1. downloads the PostgreSQL sub-chart the chart depends on;
2. runs `helm lint --strict`, which fails on any warning;
3. renders the chart three times: with the default values, with the optional security features turned on, and with an external PostgreSQL server. Rendering fails if a template is broken, even in an option that is off by default.

## `pr-title.yml`: check the pull request title

**Why:** pull requests are squash-merged and the title becomes the commit message that release-please reads. A title that does not follow the [commit convention](../CONTRIBUTING.md#commit-convention) would silently be left out of the changelog, so it is better to refuse it early.

**Job `validate`:** checks that the title has the form `type(scope): subject`, that the type is one of the allowed ones (`feat`, `fix`, `perf`, `revert`, `docs`, `style`, `refactor`, `test`, `build`, `ci`, `chore`), that the subject starts with a lowercase letter and that it does not end with a period. Breaking changes (`feat!: ...`) are accepted. When the title is wrong, the check fails with a message that says why.

## `docker.yml`: build and publish the image

**Why:** the Docker image is what actually runs in Docker Compose or Kubernetes, so it has to be built the same way every time.

**Job `build-and-push`:** builds the image from the `Dockerfile`, then publishes it to the GitHub Container Registry unless the run comes from a pull request. It is never started by a push: it runs

- on **pull requests**, to prove the image still builds, without publishing it;
- when **`release.yml`** calls it after a release;
- when you start it **by hand** from the Actions tab, to rebuild an image from a branch of your choice.

The image gets three tags: the version (`0.1.5`), `latest` and `sha-<short>`.

## `release.yml`: cut a release

**Why:** nobody should edit version numbers or write changelogs by hand. Changes reach `main` through pull requests, which are squash-merged, so each pull request becomes one commit whose message is the pull request title. This workflow reads those messages, so the titles have to follow the [commit convention](../CONTRIBUTING.md#commit-convention).

**Job `release-please`:** runs [release-please](https://github.com/googleapis/release-please), which keeps a **Release PR** open. That pull request holds the next version in `Cargo.toml`, `Cargo.lock` and `helm/Chart.yaml` (`appVersion`), and the new `CHANGELOG.md` entry. When a maintainer merges it, release-please creates the tag (`v0.1.5`) and the GitHub Release.

**Job `docker`:** starts only if a release was just created. It calls `docker.yml` to build and publish the image of that release.

```
 feature branch ──► pull request ──► squash-merged into main
                                            │
                                            ▼
                         Release PR (opened, then kept up to date)
                                            │  a maintainer merges the Release PR
                                            ▼
              tag v0.1.5 + GitHub Release ──► image ghcr.io/holobion/krynon:0.1.5
```

An image is therefore published only for a release. Merging a documentation or chart pull request builds and publishes nothing: it only updates the Release PR.

Two files at the root configure release-please: `release-please-config.json` (how versions are computed) and `.release-please-manifest.json` (the last released version). While the project is below `1.0.0`, a breaking change raises the minor version and any other releasable change raises the patch version.

## What a release produces

| Result | Where |
| ------ | ----- |
| Docker image | `ghcr.io/holobion/krynon`, listed in the **Packages** section of the repository |
| Git tag and release notes | The **Releases** page of the repository |
| Changelog | `CHANGELOG.md`, created by the first release |
| Chart `appVersion` | `helm/Chart.yaml` |

## One-time repository setup

1. In **Settings, Actions, General**, under *Workflow permissions*, enable **Allow GitHub Actions to create and approve pull requests**. Without it `release.yml` cannot open the Release PR. The repository belongs to the `Holobion` organization: when the checkbox is greyed out, an organization owner must first enable the same option in the organization's **Settings, Actions, General**.
2. In **Settings, General, Pull Requests**, keep *Allow squash merging* and set its default commit message to **Pull request title**. The title is then the message release-please reads.

Optional: to make a failing check block the merge, add a branch protection rule on `main` that requires the `Validate PR title` check. The Release PR is created with the default `GITHUB_TOKEN`, so no workflow runs on it and a required check would stay pending forever. If you want required checks, give release-please a personal access token through the `token` input of the action in `release.yml` first.

## When something goes wrong

| Symptom | What to check |
| ------- | ------------- |
| No Release PR appears | The commits do not follow the convention, or the setting above is disabled. Read the logs of the `Release` run in the Actions tab. |
| The tag exists but there is no image | The `docker` job failed. Fix the cause, then start `docker.yml` by hand from the tag. |
| The Release PR proposes the wrong version | Add a `Release-As: x.y.z` footer to a commit message. |
| `helm.yml` does not run on a pull request | The pull request does not change anything in `helm/`. This is expected. |
| `PR title` fails | Rename the pull request. The check runs again by itself when the title changes. |

To run a published image, see [`deployment.md`](deployment.md).
