# Owner-only materialization recheck

No current five-component browser release materialization and source-bound receipts were established, so the owner-only `--exclude-dependencies` fallback is not proven ready. This is a bounded read-only check, not proof that no candidate exists on any backing store.

- The canonical final output parent `.cache/b/p` is absent locally. The earlier component runs root `.cache/b/r/m/components/runs` is absent; `.cache/b/r/m` contains only `profile-guard.json`, `timing`, and `u`. These observations do not prove the state of unmounted backing images.
- The mounted `/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs` contains only `wNU3BhI`. Its owner records an end time; its report records failed Process editor and viewer compilation and says the final provenance recheck was not reached. It is not a successful source-bound component completion.
- Five `published/*/release` directories in that image contain the font packer, two repo binary publications, descriptor emitter and native transpiler, not the five required browser modules.
- The generated catalog contains `🎠️playgrounds.json` and `🧾️receipt.json`; their modification times were 2026-12-24 and 2026-12-26 respectively. Their presence does not establish current-source validation, component identity, release profile, or successful materialization.
- Full Release run `20261228T022034362Z-12554-eebl4p` remained running/unverified. Its log around 2540 seconds showed 101 completed owner checks, 243 durable owner checkpoints and 167234 source observations during graph planning.

No build, graph, compile, staging, or service mutation was launched for this check.

## Selected admission and current exact paths

The authored CLI supports `repo run @semio-tech/framework-os-dev:build-process3d-react-release --configuration=release --exclude-dependencies`: task admission includes the named task owners and declared input owners while leaving dependency tasks unscheduled. `🕸️graph/🚪️admission/🟦️.ts:225` closes source/input ownership and `🧭️discovery/🟦️.ts:49` restricts direct inference to those admitted roots, so it remains a validated selected graph and need not be exactly one owner. Ordinary selected fallback also follows a closure, rather than necessarily admitting all registry owners; only an `all` selection explicitly admits all. `--source=live` chooses the task execution tree while the graph still comes from a snapshot, per the current CLI help. A verified sealed selection can be read if present and valid; otherwise current load falls back to fresh selected graph work.

A bounded exact path recheck found `.cache/b/r/m/browser/release/modules`, `/Users/ueli/.l/3f08/x/p-16c1dec9/m/browser/release/modules`, and `.cache/b/p/m/vite/release/3cba2831eaad8f2e/out` all ENOENT. The required same-cut five component receipt/transpile pairs and release materializations are therefore not established, so this route is not presently a verified owner-only release fallback. This does not prove absence from unmounted or remote stores. No graph, build or cache scan was started.

## Required snapshot and explicit retry

The authored canonical `repo run @semio-tech/framework-os-dev:build-process3d-react-release --configuration=release --source=snapshot` requests a required root-mode source snapshot. The generated `build-{variant}-react-release` family recognizes this target and supplies a literal store-receipt output. The snapshot door sets `required:true`; missing, failed or inconsistent capture is refused rather than continuing inline on the live tree. Graph and task execute on the immutable snapshot, with declared outputs published on success.

For a later retry on a retained capture, `--source=snapshot --snapshot=last` or `--snapshot=sha256:<full digest>` explicitly pins the same task and roots; a missing, busy or nonmatching lane is refused, rather than recaptured. In contrast, `SEMIO_SOURCE_SNAPSHOT_REUSE=last` is an automatic preference and recaptures when reuse is unavailable. These are current authored contracts, not proof the older sealed executable can serve them or that an eligible retained capture exists. No capture, graph or build was started by this audit.
