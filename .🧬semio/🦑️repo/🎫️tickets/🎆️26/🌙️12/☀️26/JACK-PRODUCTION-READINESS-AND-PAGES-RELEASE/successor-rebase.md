# Successor stage rebase

`successor-rebase.mjs` and `successor-rebase-pins.json` are ticket inputs for refreshing jo after jn lands. The pins cover every file and path in both current stage inventories; a subsequent change to either stage refuses the operation. The helper does not alter jn, jo, or live files. It requires the repository root as the current directory and accepts only a fresh two-letter `j` stage name under this ticket's generated folder.

Read-only checks:

```sh
repo tools exec --light node -- <ticket>/successor-rebase.mjs --self-test
repo tools exec --light node -- <ticket>/successor-rebase.mjs --plan
```

The synthetic self-test exercises exact overlap, dropping a landed predecessor file, deletion and original deletion-base retention, source drift in every category, stage overlap edits, corrupt base, duplicate deletion, path traversal, before-land refusal, simulated landing, and the 256-character boundary. It passed in Repo run `20261228T032701481Z-9292-r9xqyc`. Actual-stage dry-run passed in `20261228T032650931Z-8653-x88ivc`: it projects 23 dropped identical predecessor files, 11 remaining writes, two preserved deletions, and maximum output path 249 UTF-16 code units. The sole differing overlap is the LSP package script, whose new base is exactly the jn candidate `0565fb3ba6b125c2bb0a23604239c46b743b7d771746c286de25ce93eb145f24`. `--plan` simulates jn's landing after verifying each current predecessor source is either its pinned old base or its exact candidate; it is not evidence that jn landed.

After jn has actually landed and a destination does not already exist:

```sh
repo tools exec --light node -- <ticket>/successor-rebase.mjs --write jp
```

The cumulative `ju` stage is also pinned. `--plan ju` passed against the actual stages and projects 23 dropped writes, 25 retained writes, three deletions and a 249-character maximum. It reads the composed stage's missing base copies from the original content-addressed stage files and verifies each digest. `--write jv ju` correctly refused while the predecessor's locked Cargo file had not landed. When `jn` lands exactly, the same write command creates `jv` with its verified base copies.

`--write` refuses unless every predecessor write is already byte-for-byte present in live, and every remaining jo base, deletion, and new-file absence still matches. It copies the original deletion bases and verifies the written candidate and base bytes, rechecks both pinned input stages and live state, and writes `stage.json` last. A failure during creation may leave an incomplete generated destination without a manifest; inspect and remove that incomplete output before retrying. Successful creation is not a landing or build receipt: run the normal Repo staged checks and landing against the newly created stage, which revalidates the live tree. Concurrent changes after the helper's final read remain subject to that landing check.
