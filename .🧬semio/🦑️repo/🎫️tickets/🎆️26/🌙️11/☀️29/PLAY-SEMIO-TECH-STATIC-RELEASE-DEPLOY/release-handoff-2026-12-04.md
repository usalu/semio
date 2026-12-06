# Play Release Handoff 2026-12-04

The path from a finished frozen Play build to `play.semio-tech.com`. All four Play release targets declare `executionSource: snapshot`. They run in root mode on lane `source-<hash>`, which adds the roots `♻️mit-bestand`, `🧪️tests`, `.config`, `.cargo` and `media`. See [frozen-execution-2026-12-04.md](frozen-execution-2026-12-04.md).

## Target Audit

| Target | Reads | Writes | Snapshot verdict |
|---|---|---|---|
| `build` | lane sources; live machine caches | Pages cohort into the machine-wide `products` cache store (live); `{projectRoot}/.🧾️store/build.json` (declared, published back) | valid |
| `release-verify` | cohort from the `products` store (live); generated catalog `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` as captured into the lane | nothing | valid, but see Prerequisites |
| `release-export` | cohort from the `products` store (live) | an absolute folder argument is written directly; the default `🏢️semio-tech/🎡️play/dist/cdn` was lost with the lane | **fixed**: now declares `outputs: ["{projectRoot}/dist/cdn"]` |
| `test-release` | cohort from the `products` store | reports go to `$SEMIO_TICKET_DIR/🗑️generated/play-release-e2e`; without that variable they go to `dist/reports/release-e2e` in the lane and are dropped | valid; set `SEMIO_TICKET_DIR` |

All declared outputs are literal; there are no globs. Publication leaves alone any output that the lane does not hold (`snapshotPublishOutputsV1`). Exporting to an external folder therefore never touches the live `dist/cdn`.

The verify, export and test-release scripts use `actualMode`. It requires `SEMIO_BUILD_MODE` to match the caller's build mode, so each of these tasks must get `--configuration=release` to read the release cohort.

### Change

- `🏢️semio-tech/🎡️play/📋️project.json`: `release-export.outputs` changed from `[]` to `["{projectRoot}/dist/cdn"]`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🎯️source/🧪️tests/🟦️.ts`: the real-checkout plan test now asserts that output.
- Verification: `repo test-file -- …/📸️snapshot/🎯️source/🧪️tests/🟦️.ts` gave 7 pass, 0 fail and 84 expects. I did not run `--dry-run`, because the host is under critical memory pressure while the frozen build runs.

## Prerequisites

My earlier claim that `release.prerequisites` is "never executed" was wrong; the correction follows.

**The design is task dependencies.** The graph inference `withReleasePipelinePreparation` (`🕸️graph/📥️inference/🧩️component-targets/🟨️.mjs:119`) sets `build.dependsOn` to the declared prerequisites plus the native generators of every component crate and job root. The build driver itself correctly ignores the field. So `repo run @semio-tech/semio-tech-play:build` runs `workspace:deps-wasm`, `@semio-tech/plugin-registry:generate` and `@semio-tech/assets:build` first.

**The actual bug is snapshot execution.** In root mode the whole closure runs inside the build's lane. Only the requested task's declared outputs are published back (`snapshotRunV1`, `asked.publish`). The catalog that `plugin-registry:generate` writes to `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` stays in the discarded lane. `release-verify` is a separate snapshot run: it captured the stale, gitignored live catalog (2026-11-28) and compared it with a fresh render of its own lane sources.

**Fix (schema-level task dependency, no new mechanism):** `release-verify` now declares `dependsOn: ["@semio-tech/plugin-registry:generate"]`. The catalog is therefore regenerated inside verify's own lane from the same sources it renders. The render check compares like with like. The cohort check (every module page equals the file the catalog binds) then fails only if the descriptors really changed since the build, which is a real stale-release finding. `release-export` and `test-release` read only the published cohort and need no catalog.

Test: the real-checkout plan test in `📸️snapshot/🎯️source/🧪️tests/🟦️.ts` now asserts that the build's prerequisites contain the generator and that `release-verify` depends on it. `repo test-file` gave 7 pass, 0 fail, 86 expects.

**Currently running release (started before the fix):** no manual `plugin-registry:generate` is needed. `release-verify` reads its `dependsOn` from its own snapshot capture, which already holds the edited manifest, so it regenerates the catalog itself. A manual run would only refresh the live copy for other consumers.

## Command Sequence

```bash
repo run @semio-tech/semio-tech-play:build --configuration=release
```
```bash
repo run @semio-tech/semio-tech-play:release-verify --configuration=release
```
```bash
repo run @semio-tech/semio-tech-play:release-export --configuration=release -- /Users/ueli/Documents/play-semio-tech-export-2026-12-04
```
```bash
SEMIO_TICKET_DIR="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/PLAY-SEMIO-TECH-STATIC-RELEASE-DEPLOY" repo run @semio-tech/semio-tech-play:test-release --configuration=release
```

The export folder must be absolute. A relative path resolves inside the lane and is discarded. It must also be absent or empty; the export stages in `<folder>.partial` and then renames it. Do not export into the deploy repo directly, because the repo is not empty.

## Deploy

The export holds one folder per family plus `🔣️cohort.json` and `🔣️cdn.json`. The families are `play`, `map`, `media` and `modules`. Hosts come from `playPageHost`: `play` maps to `play.semio-tech.com`, and every other family maps to `<family>.assets.semio-tech.com`. Each family folder brings its own `CNAME`, `.nojekyll` and `_headers`.

```bash
rsync -a --delete --exclude .git /Users/ueli/Documents/play-semio-tech-export-2026-12-04/play/ /Users/ueli/Documents/play.semio-tech.com/
```
```bash
git -C /Users/ueli/Documents/play.semio-tech.com status --short
```

Check that `CNAME` still reads `play.semio-tech.com` before committing in the deploy repo.

**Gap:** only the `play` family has a deploy target on this machine. Families `map`, `media` and `modules` serve from `*.assets.semio-tech.com`, and there is no checkout for those hosts under `/Users/ueli/Documents`. A release whose `play` pages point at satellite origins that were never uploaded will 404 on those assets.

## Deploy Repo State

`/Users/ueli/Documents/play.semio-tech.com` was inspected read-only:

- The working tree is clean: `git status --short` prints nothing.
- Branch `⛳️wip` tracks `origin/⛳️wip` at `a9056c5`. The remote is `github.com/usalu/play.semio-tech.com`.
- It still holds the old flat site: `index.html`, `404.html`, `assets/`, `🔌️plugin-modules/`, `CNAME` (`play.semio-tech.com`), `.nojekyll`, plus the stale artifacts `.nx-artifact.json` and `.DS_Store`. The `--delete` rsync removes those stale files.
