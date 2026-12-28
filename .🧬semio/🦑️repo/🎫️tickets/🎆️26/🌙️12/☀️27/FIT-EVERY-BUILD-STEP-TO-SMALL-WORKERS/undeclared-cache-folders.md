# 📁️ Folders directly below `.cache` that no ledger area names

27 December 2026. Source: literal `.cache` paths in `🧰️framework` (tests excluded) and targeted `git grep`. Paths built wholly from variables, and `✏️s`, `🌎️hub`, `🎓️teaching` and others outside `🧰️framework`, were not searched systematically. Since stage `mesh-unknown-folders-stay-stage` the mesh keeps and names every folder below; `repo cache gc` still deletes them (another session).

## Made by our programs

| Folder | Maker | Can be made again | What it needs |
|---|---|---|---|
| `ticket-build-leases` | `📚️library/🏗️build/🔒️leases/🎫️ticket-build/🟦️.ts` 44 (`directory` in its `🧬️schema/🔣️.json` 8) | yes: lease and queue records | new ledger area (below) |
| `rp-XXXXXX` | `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts` 349 and 375, `mkdtemp(join(cut.state,"rp-"))`, `cut.state` is `.cache` | yes: compiler captures of one release | no area; fix the maker (below) |
| `fr-XXXXXX` | same file 151 | yes: signing scratch | same fix |
| `land` | `📚️library/🏗️build/🚉️land/🕸️round/🟦️.ts` 21 (`land/cargo-manifests.json`) | yes: manifest index cache | do not declare a folder called `land` (could be a person's); move the file to `semio/land/cargo-manifests.json`, which the area `typescript-project` (tree `semio`) already covers |

### Ledger entry for `📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json` `areas`

```json
{"id": "ticket-build-leases", "root": "native", "kind": "tree", "directory": "ticket-build-leases", "budget": {"bytes": 16777216}, "collect": {"unusedAgeMs": 86400000, "quietMs": 43200000, "custody": "quiet"}, "writers": ["🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔒️leases/🎫️ticket-build/🟦️.ts"], "purpose": {"en": "Queue and holder records of the one heavy build per ticket.", "de": "Warteschlange und Halter des einen schweren Builds je Ticket."}}
```

`quietMs` is the lease's `maximumHoldMilliseconds`.

### `rp-` and `fr-` left-overs

Both are removed in a `finally`; a killed process skips it. Repair: create them with `createScratchDirectoryV1` (`🔨️modules/🏃️process/🧹️scratch/🟦️.ts`) below the `.cache` of `cut.origin`, so they are `scratch/<pid>-rp-…` and the `scratch` area (custody `pid`) collects those of dead processes. Check first that release binaries fit that area's 512 MiB budget; live units are never taken. The existing `rp-*` folders on workers are not empty in every case: they stay until somebody removes them, or go by `rmdir` when wholly empty.

## Legacy, no maker left

- `x` and `compiler/darwin`: old compiler lane images, handled by pattern and content in `🥚️leaked-births` (`obsolete`). No ledger entry: `x` alone could be anything.
- `test-admission`: already a ledger retirement; the mesh counts it as named.

## Read but never written

- `dashboard`: `🤝️shared-worktree/👷️worker-status/🎛️dashboard/🟦️.ts` 146 reads `.cache/dashboard`; no writer found.

## The folders found on workers

| Folder | Maker in our code | Verdict |
|---|---|---|
| `live-tree` | nobody | rescued work of a person or session |
| `native-mcp` | nobody; only a blocker report of g1-m14 names `.cache/native-mcp/queue` as its area | made by a session |
| `fleet-view-tests` | nobody (a crate is called `…fleet-view`, it does not write there) | made by hand or by a session |
| `db` (g1-m05, Cargo output) | nobody: no `CARGO_TARGET_DIR` or `--target-dir` of ours names `.cache/db` | made by hand or by a session |
| `rp-WOSh2t` | release producer (above) | ours |
