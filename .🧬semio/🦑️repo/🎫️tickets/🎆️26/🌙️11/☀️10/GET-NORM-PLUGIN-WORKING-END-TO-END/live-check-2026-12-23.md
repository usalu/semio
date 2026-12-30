# Light check of live, 23 December about 17:10

## Manifests and locks

`repo cargo … metadata --offline --locked` on live: **fails for all four workspaces** (root, `🧰️framework`, `⚖️en1990`, `🌎️hub`).

1. `🧰️framework/…/📡️spr/🧵️channel/📦️archive/📦️packages/🦀️rust/Cargo.toml` (16:51) declares `semio-framework-replication-ids` twice (lines 25 and 32, identical): no workspace that reaches it loads. Not held; not edited by me.
2. On a mirror of manifests and locks with that line removed, `--locked` still refuses all four: every lock is behind its manifests. `update --workspace --offline` settles them on the mirror without any download and without any external package change:

| Workspace | Added | Removed | Other dependency lines changed |
|---|---|---|---|
| root | 0 | 1 (`semio-framework-blob-port`) | 3 |
| `🧰️framework` | 2 | 0 | 2 |
| `⚖️en1990` | 2 (`original-actor-context`, `original-turn-output`) | 0 | 13 |
| `🌎️hub` | 13 | 0 | 66 |

No lock in live was touched.

## Held `🎞️command/📥️custody/🛂️manifest/🦀️.rs` (origin g1-m21)

Patch `original-manifest-custody-merge.patch`, **not applied, not compiled**. Three-way merge; the only conflict is `admit_archive_abandon`, where ours stays.

| Name | Defined by | Users in live |
|---|---|---|
| `original_manifest_decoder_ownership_law` | theirs | 1 (`original-view-read.rs`) |
| `original_manifest_imported_view_law` | theirs | 1 (`original-view-read.rs`) |
| `settle_refused_dispatch` | theirs | 0 (its caller is the held remote `🔀️plugin-exchange`) |
| `admit_archive_abandon`, ours `(capacity, prepare, make, cx)` | ours | 1 production caller (`🔀️plugin-exchange`) |
| `admit_archive_abandon`, theirs `(capacity, prepare, cx)` | theirs | 1 test (`🛂️manifest/🧪️tests/🦀️.rs`), 0 production |

The custody test calls their form, so it does not compile today and will not with this patch; `original-view-read.rs` gets its two laws. Also taken from them: decoder admission charged and credited per command (`charged`, `charge_decoder`, `release_decoder_ownership`, both present in live's job context) and re-entry of manifest admission while its construction is not empty.

## Repeat at 17:41

`repo cargo --store=shared --configuration=prototype -- metadata --locked --offline` on live, after no job was waiting for memory:

- The duplicate key is gone: all four manifest trees now load up to the lock check.
- **All four locks still lag** (root, `🧰️framework`, `⚖️en1990`, `🌎️hub`): cargo refuses with "cannot update the lock file … because --locked was passed".
- How far they lag was not measured again (no mirror this time). No file in live was edited.
