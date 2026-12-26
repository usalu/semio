# 🛬️ Landing plan: live-next into the live tree

Dry run of 24 December, {TIME}. Nothing was written into the live tree. The numbers age quickly: repeat `sh landing-dry-run.sh`, `python3 landing-names.py`, `python3 landing-batches.py` and `python3 landing-doc.py '<time>'` right before the landing.

## What has to be settled first

1. **517 files the build needs are in no publication** (24 December 23:50; 935 at 22:50), 25 more only in an older text. Blocker g1-m14-719. We land only our own files. **None of ours needs one of them** (`landing-depends.py`, table `live-tree/landing-depends.tsv`).
   - **The hub loads after our landing.** The manifests of nest the hub needs are published since. Tested with the manifests alone (`hub-lock-test.sh`): live's manifest with nest, our lock with nest, `--locked`. Condition: these manifests have really arrived in live here; at 23:50 none of the ten the hub names had. Before writing the lock, run the test again and look at live itself.
   - **One lock is enough, the one with nest.** It also loads when nest's lines are not in the manifest. A lock without nest fails as soon as they are, so it is not made. If a single manifest of nest is missing, the hub loads with neither.
   - **Still broken until the authors publish, with or without us:** nest (sources of the engine), the stdio-cad component (DWG crates `edits` and `scene`), remodel (`io/🔎️inspection`).
   - Four files of trinity's `rewriting/🤖️generated` (rule, registry, index) equal the author's and land with ours.
2. **The replica of this Mac publishes too slowly:** 9 to 38 files an hour since 11:00. About 540 files are new to the fleet (blocker g1-m18-656).
3. **The replica may refuse 273 norm files.** They restore the state before a rollback of 17 December. The fleet has seen these texts, so the replica treats them as old; this morning at 10:06 a restart replaced them in live. Its owner has to say how a restored text is published. Without that, norm falls back again after the landing.
4. **A pause of the others**, at least for lowpoly, remodel, forms, layout, trinity and stdio, whose authors publish every few minutes.

## Size

| Files | Action | Reason |
|---|---|---|
{NUMBERS}

`write`: our text goes into live. `keep`: the text in live stays, or the newer one that is still on its way. `merge`: merged automatically. `hand` and `group`: see below. `lock`: made again at the end.

**Corrected since the numbers of 18:43.** The earlier dry run would have written over 17 newer files of others: files I had taken in once and out again counted as taken in. They now stay as they are: g1-m01's tool-run change (15) and g1-m15's surface change (2).

## Order

Tested by names on live plus the batches so far (`landing-batches.py`, table `live-tree/landing-batches.tsv`): after every batch no name is used that is declared nowhere, apart from the places named below. Signatures, fields and enum variants are not seen by this test, only the compiler sees them.

| Batch | Files | Content | Proof before the next one |
|---|---|---|---|
| 0 | 156 | New files that nothing mounts yet: energy 115, bim 15, framework 23, trinity 2, one more | `missing-mounts.py` finds no more gaps than before |
| 1 | 15 | Framework modules: decoding, job context, diagnostic, argument schema, styling | check of the 9 crates below |
| 2 | 22 | Store and history | check of the 11 crates below |
| 3 and 4 together | 86 | Plugin framework, other os modules, gateway | check of `semio-os-mcp` and `semio-plugin` |
| 5 | 2 | Hub manifest, note's component | `loads.sh` for the three workspaces, check of `semio-hub-note-component` |
| 6 | the rest | Plugins, one after the other | `semio-hub-<plugin>-component`, see below |
| 7 | 181 | Lock files, made again from the manifests | `loads.sh`, `live-lock.py` |
| 8 | 2 | `🦑️repo`: four folder names in `taxonomy.json`, one client file | only with its owner's approval |

- **Batches 3 and 4 cannot be separated:** `renew_command_currencies` goes out of the plugin host and out of the gateway.
- **Order within batch 6:** first plugins only we changed (norm, fem, energy, bim, note, puzzle, and the small ones), then those with one decision per group (block, architect, process, stdio, draw, raster, gis), at the end those whose authors are at work (forms, lowpoly, remodel, trinity, layout, shooting, playbook).
- **lowpoly and remodel must start from the author's text.** With ours, two names their newer files use would be gone: `parsed_mutations` and `REMODELING_IMPORT_MAXIMUM_BYTES`.

Crates of batch 1: `semio-framework-diagnostic`, `semio-framework-value-native-receiving-frame`, `semio-framework-value-native-receiver-protocol`, `semio-ui-styling`, `semio-ui-wgpu-render`, `semio-framework-manifest-arg-schema`, `semio-framework-test-fixtures`, `semio-framework-job-context`, `semio-framework-job`.

Crates of batch 2: `semio-os-store-initialization-runtime`, `semio-os-store-initialization-replay`, `semio-os-store-ledger`, `semio-os-store-replay-post`, `semio-os-store-sync-native`, `semio-os-store-sync-folder`, `semio-os-store-read`, `semio-os-store-text-io`, `semio-os-kernel`, `semio-os-store-canonical-json`, `semio-os-history-schema`.

### Rehearsal

The finished result stands in `.cache/live-tree/view`: live, the publications of others that are still on their way to this Mac, and our landing on top. Nobody has compiled this mixture yet. `sh landing-all.sh` builds it again in place and writes only files that differ. `live-tree/rehearsal.tsv` holds source, SHA-256 and path of every file that differs from live; **the landing copies exactly these bytes**; rows marked `read from …` and `others, not here yet` come from their authors, not from us. All 903 files to write, merge, resolve or decide are in it; nothing is held back. The final build comes from this copy.

- **By-hand files:** solved by rules per conflict (`live-tree/landing-resolve.json`, `landing-resolve.py`), so they can be repeated when an author publishes again. A new conflict without a rule stops the script.
- **Files where our text wins against a newer one:** `live-tree/landing-ours.tsv`. The newer manifest of vdi3805's inferences drops two crates its code imports; the published manifest of `tests-05-4` lists a dependency twice. The newer test manifest of sequence drops two crates its code imports.
- **Found by the rehearsal and corrected:** automatic merges of manifests could name an entry twice (gismap, remodel).
- **Not in it:** the two files under `🦑️repo`.

**Checked so far, nothing compiled:** the three workspaces load with `--locked`; all landed Rust files parse; every three-way file holds the names of both sides, except those the author replaced; the imports of the gateway and all plugins miss nothing that live-next does not miss as well.

**Commands:** the copy registers 2,445; none that live or live-next has is missing (`live-tree/view-commands.md`, made by `view-commands.py <view> <live> <live-next>`).

**State of 25 December 02:13.** A run is now: `origin-group.py` per author, `sh landing-all.sh`, `sh view-finish.sh`. The last one puts later changes of live-next on top (`view-late.py`), makes the locks again (`view-locks.sh`) and runs the checks by name: `half-changes.py` (a use whose definition only a newer publication has), `view-undefined.py` (names, constants of a type, private fields; read the hits), `live-uses.py` (crates used and not declared).

- **g1-server announces what its own disk holds, often an older text, with a new time.** For the manifests of g1-m21's group ours wins whoever announces them; in folders read from an author the author's disk wins.
- **Added by us:** the test dependency `semio-framework-async-macros` in semio-os-store-text-io (no version of the manifest has it).
- **`✏️s/Cargo.lock` does not load with `--locked`,** in live-next neither. It needs packages this Mac's index does not know. Nothing we build asks there.

**Read from the authors.** `origin-group.py <machine> <folder>…` compares a folder on the author's machine with the publications and reads what is unpublished or newer. The folders are in `live-tree/rehearsal-origins.tsv`; read them again before the landing, since the authors go on working. A publication newer than the reading wins. A group that has to fall back to live-next goes into `live-tree/rehearsal-fallback.tsv` (none now):

{EXCEPTIONS}

### After every batch, on live

1. `python3 landing-check.py <list>`: every written file still has our text. Again after 10 minutes, and once more when the replica has published it.
2. `python3 landing-names-check.py`: every three-way file holds the names of both sides. Tried before the landing it reports gaps, as it must: 38 lists in live, 32 in live-next. Names given up on purpose stand in `live-tree/landing-names-waived.tsv`.
3. After batch 7: `sh freeze-check.sh --before-build <live tree>`, because the components are not rebuilt yet; `--after-build` once they are. It runs for more than 6 minutes, so start it in the background.

Before batch 1 the present text of every file that will be written is kept, so that a batch can be taken back.

## Held-back groups now

| Group | State at 19:01 | In the landing |
|---|---|---|
| `🦑️repo` | 87 newer files; the missing `store-reach` has arrived | live stays |
| g1-m01's tool-run change | complete, published since about 19:20 | live stays |
| g1-m15's reactor surfaces | complete: `copy_extent` is in live now | live stays |
| lowpoly, three files | the exchange half has been published, the author goes on | by hand, from the author's text |
| manifest of `tests-05-4` | live and live-next hold the same text now | nothing to do |
| energy, window kits | no longer held, both are in live-next | ours |
