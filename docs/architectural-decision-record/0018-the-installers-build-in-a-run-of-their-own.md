# The installers build in a run of their own

**Status: proposed** in the pull request that splits CI into parallel jobs.

A merge to `main` ran one workflow, `release.yml`: the pull request's checks again (`ci.yml`), semantic-release, then the Desktop App's installers for Windows, macOS and Linux, then the Release's publishing, with the Browser Version's deploy beside them. It took about 16 minutes, and 11 of them were `desktop-release`, the Windows release build: `pnpm desktop:build` alone is about 8 minutes, a fat-LTO build of the whole app (`[profile.release]` in `Cargo.toml`), and macOS and Linux take 7 and 5. Nothing about the pipeline's shape could make that wait shorter: the three builds already ran at once, and each is one compile.

## Decision

**`release.yml` checks, tags and deploys; `installers.yml` builds and publishes.** After a merge, `release.yml` runs the checks, semantic-release and the Pages deploy, about five minutes, as before. When semantic-release has made a version, or the newest tag's Release is still a draft without its installers, its `release` job starts `installers.yml` for that tag (`gh workflow run`, with `actions: write`; a `workflow_dispatch` is one of the few events the `GITHUB_TOKEN` may start). Unless a run for the tag is already queued or going.

`installers.yml` is what `release.yml`'s `desktop-release`, `desktop-macos`, `desktop-linux-packages` and `publish` jobs were, unchanged, after a `prepare` job that checks the tag, makes its draft Release if it has none (a tag built by hand), and works out whether it is made the latest (only the newest tag's). Building a tag by hand moves with them: *Actions → Installers → Run workflow*, or `gh workflow run installers.yml -f tag=v1.6.0`, in place of `release.yml`'s `tag` input. Its runs are named `Installers <tag>`, one at a time per tag and never cancelled.

**The pull request's checks run as many jobs at once.** `ci.yml` was already parallel, and each job's slowest part is now a job of its own: Rust and JavaScript lint apart, the UI tests in three shards apart from typecheck and the build, the ASIO Clippy build apart from the Windows desktop tests, and the VST3 SDK's CMake build cached between runs. A run takes as long as its slowest job, about three minutes with warm caches.

## Consequences

- A merge to `main` is checked, released and on Pages in about five minutes. The installers follow in their own run, which takes as long as before.
- The Release stays a draft until the Installers run publishes it, as it stayed a draft until `publish` did, so the updater never sees a Release without its installers or `latest.json`.
- A failed Installers run is finished by the next merge, as a failed build was: its Release is still a draft. It can also be re-run, or started by hand for the tag.
- `installers.yml` can only be started once it is on `main` (GitHub dispatches only workflows on the default branch), so its first run is the first release after this change merges.
