# Visible frame placement and independent text stories

The catalogue's keyboard and drag placement paths both route through `AddFrame`. The command previously reused the first existing story or assumed `story-1` was present. A blank document could not create its first catalogue text frame, and a document with text could show edits in unrelated frames. The command now emits a new operation-owned empty story and its text frame in the same mutation batch. Pointer drawing already creates an independent story.

The shared placement helper now chooses the first visible unlocked local layer. A layerless page still receives a default layer, and a page whose layers are hidden or locked receives a localized notice before pointer placement. Catalogue creation, regular drops, Clipboard Paste and committed Original image placement share the routing check. The selected layer must already be eligible, with no visibility or lock flag changed by the command.

## Verification

- SQLite independently reproduced both text-story failures (`20261227T124220787Z-1164-5exfjq`) and passed blank and populated documents, independent edits and transaction rollback after the change (`20261227T124450915Z-10879-jn24h8`).
- The independent SQLite rank/eligibility oracle reproduced two invisible placements (`20261227T124330151Z-5036-ygb9j9`) and passed all four neutral stacks after the change (`20261227T124358001Z-7683-4y1l55`).
- Tree-sitter parsed the seven affected Rust files (`20261227T124437582Z-9958-cjp7zn`). The language-neutral fixtures also feed the actual Rust command and mounted edit tests. Native execution and the Pages keyboard and catalogue journeys remain to be verified on a later live cut.

These changes are in the live workspace. The sealed replay still builds the earlier pinned guest and host.
