# WFC remote build route and limits

Read-only audit, 2026-12-28. No remote build, collection, lease change, or restart was requested.

The supported catalog admits `run` on a fleet worker with a single task and `--configuration`, `--source`, `--snapshot`, and `--exclude-dependencies` options. For the covering production bundle, a possible request after the active native lane stops is:

```sh
repo fleet run --on g1-m21 --seconds=14400 run @semio-tech/framework-os-dev:build-bitmap-react --configuration=release --source=snapshot
```

This is not a guaranteed available worker: `repo fleet status --section=hosts --json` sampled g1-m21 as free with 86,616,432,640 disk bytes and `repo fleet why-not-ready g1-m21` said setup ready and registered. Both are time-sensitive; recheck them and the worker admission before use. `--on any` selects an eligible worker, while the named form avoids local fallback. The selected worker must have the requester applied replica cut, capability, resources and readiness; its snapshot captures its own eligible replica state. An applied replica cut does not itself prove byte-identical unreplicated edits or that the worker holds the requester existing source snapshot. Compare the returned actual source identity and manifests before crediting it to a particular cut.

Direct `repo fleet run --on g1-m21 run semio-hub-wfc-component:build-site --configuration=release --source=snapshot` is not a usable full publication route under the present interface: the publisher requires `--destination`, but the remote `run` catalog admits no destination or target-argument passthrough. Generic `run` has no remote candidate-output argument; the worker artifact-return implementation handles Cargo WASM and carried-source lanes rather than arbitrary `build-site` output. Consequently a success status or output left on the worker is not a returned candidate. Fleet collect means cleanup, not artifact retrieval. The generic remote artifact contract also limits a returned set to 64 files; the audited WFC candidate has 219 manifest entries.

The prior [Pages release evidence](wfc-pages-release.md) records the intended group-cache recovery: a matching local run restores declared outputs if the group cache contains and serves them. The previous probe received HTTP 503; today's `repo remote-cache status` returned `Invalid remote-cache observation`, so neither current connectivity nor a hit is proven. A matching local run still faces local disk/capacity admission and may instead rebuild; do not treat a remote exit as proof of local materialization. After an actually verified local covering bundle exists, the normal publisher command is:

```sh
repo run semio-hub-wfc-component:build-site --language=en --configuration=release -- --destination /Users/ueli/Documents/wfc.semio-tech.com --dry-run
```

A successful dry run is a preview only. A candidate must actually be materialized, including every manifest entry and receipt; verify digests and run packed browser tests on that exact receipt before any promotion. An external destination write is not implied by the remote build. Existing staged checkout receipt `c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b` is not evidence for a newer cut.

For a retry, `repo run --source=snapshot --snapshot=<full sha256:digest>` reuses an earlier held snapshot only if that task lane on the executing checkout retains that exact digest and is free; otherwise it refuses. The remote catalog accepts a full digest, not `last`; a requester-side snapshot digest is not automatically transferred to another worker. Record the worker, full snapshot and resulting receipt, and ask the same worker only while its matching lane remains available. `repo run --help` documents same-checkout `--snapshot=last`, but it is not admitted by the fleet run snapshot argument. Previously completed content-keyed stages can be reused only when source, tool, environment and receipt checks match, with a healthy cache and available space; failed/incomplete work is not a completed artifact and a restart is not guaranteed to resume from a checkpoint. The prior 30-minute fleet attempt did save checkpoints but timed out; its longer retry was refused when worker readiness went stale.

Sources: `repo fleet run --help`, `repo run --help`, catalog `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json`, remote worker `…/🌐️remote-execution/🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts`, artifact policy `…/🛰️remote-operation/📦️artifacts/🟦️.ts`, publisher `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts`, and [release sequencing](release-sequence-audit.md).
