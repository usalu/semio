# Gate 38: older entries under .cache/f/lost (prepared in scratch, not landed)

Ops added to the verb `lost` (read-only, same protections as the rounds):
- `{op:"entries",sinceMs,after,limit}`: children of `.cache/f/lost` that are no rounds (names of one path part, at most 200 characters, no separator or control character, not `.`/`..`/`.lost.json`, not matching the round pattern): `{entry,kind,writtenMs,bytes}` in name order with a cursor `next`.
- `{op:"tree",entry}`: files below one entry (links listed, never entered; at most 2000 files and 12 levels, `truncated` says a bound was hit); a child that is a file is one row with path `""`.
- `{op:"fetch",files:[{entry,path}]}`: bytes of named files within the limits of `read` (200 files, 1 MiB each, 3 MiB total), each part of the way checked with lstat, real path kept below the lost directory.
Cost: one readdir plus one lstat per entry for `entries` (m12's 149 entries are one page), one bounded walk per `tree`, no hashing except for what is read.

Files (scratch tree, repo path = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/` + path; live bases are the landed versions):
- 🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json 9c053c85aae8 -> 387f5173774f (gateVersion 38, `lost.legacy`, 3 EN/DE messages)
- 🔁️replica/🧷️sidecars/🕸️mesh/🧺️lost/🟨️.mjs 68e004928779 -> 73342e0dff09
- 🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs dbbcc3f11c2c -> 9c26e6d65cec (meshGateVersionV1 38, `meshLostV1` dispatch)
- 🔁️replica/🧷️sidecars/🕸️mesh/🧺️lost/🟨️.d.mts 4e803a7a823f -> 93a25f24b811
- new: 🧺️lost/🧪️tests/🧫️fixtures/🗃️legacy.json c9936bcd430f, 🐍️oracle/🗃️legacy.py 170b6b8ea0a2, 🗃️legacy.test.ts bd6cdbf6f531

Tests (scratch): legacy test 5 pass; oracle 22 checks 0 failures; rounds test 9, lost 12, reclaim 20, mesh 57 pass; rounds oracle 58 checks.

What it needs on a worker: gate version 38 (a gate 37 answers `lost` ops `entries`/`tree`/`fetch` with an error "op must be list or read").
- Synced worker: landing the files is enough for the INSTALLED gate (the daemon sidecar provisions it after it restarts onto the new code, as 37 did); the sealed gate stays older, which does not matter for the verb (sshd runs the installed `mesh.mjs`).
- Sync-off worker, or to seal it: adopt of a sealed snapshot. Build it as for 57 but from the tree with 38 and with the raised boot program (fc0a018ba2eb). Then m13 and m16 (installed boot 57 = the same file) answer `current`, the gate is refreshed and adopt does NOT restart. A worker at boot 56 with the older boot file answers `refused-same-version` (no gate refresh, restart anyway): it needs the 57 adopt first.
