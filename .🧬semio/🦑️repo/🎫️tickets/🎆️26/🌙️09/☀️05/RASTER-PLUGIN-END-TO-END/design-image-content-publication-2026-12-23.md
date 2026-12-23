# Images by content instead of inline in every render (raster-colour, 2026-12-23)

## Mechanism: the existing one

`SceneContent` (request by reference, pages, `gone`, one request batch at a time), already used by the world3d meshes lane
and the canvas2d manifest. The tile note names the same request pattern for tiles. No second mechanism.

## Contract

`assetsJson` keeps its object shape; `data` is replaced by `content`:

```json
{"<assetId>":{"digest":"<opaque key of the visible pixels>","mime":"<encoding>","width":W,"height":H,"content":"<fnv16>.<bytes>[+…]"}}
```

- The content text is the base64 image (`mime` decides the encoding; PNG today) as a JSON string, so for a receiver that asks for nothing `SceneContent::inline`
  yields exactly today's lane (`"data":"…"`). Native wgpu stays unchanged until it has a store.
- `digest` is an opaque key that changes exactly when the visible pixels change (cache key, ledger key); today the pixel hash. `content` is only the transport address inside one surface.
- Tiles later: an entry lists parts; some may have no content (empty or one colour). Request, cache and release stay.
- A host derives nothing from base64 or the encoding outside the decoder; sizes are `width`/`height`.
- No previous picture for a missing image: a neutral placeholder with a status text (EN, DE), never an empty layer.

## Guest (raster)

- The encode memo also keeps each image's content reference (`insert_keyed`): a render hashes no image again.
- Composite, navigator and both viewer windows publish with `prepare_scene_pages_with_content` when the body's
  receiver advertised content, else as today.
- A digest never published to that surface of the window is pushed without a request, so a stroke tick needs no round
  trip and undo sends no image bytes. The guest remembers the last 256 digests per window and surface; a host that
  dropped one asks. Pushed images of visible layers come first, hidden ones last. Everything else is answered on request.

## React

- `paint-2d` joins the action view's paging kinds.
- One image cache per page, keyed by `digest`, shared by all paint surfaces: only missing digests are requested.
  It keeps every digest a mounted surface names, plus unused ones up to 64 MiB (so undo needs no request).
- The scene is never held back for images: camera, layers and brush update at once; a layer whose new image is still
  arriving keeps showing its previous one (the session is not told to release or replace it).
- `Paint2dHost` consumers read records with `data` as before; a record without `data` is "not here yet".

## wgpu (after geometry's compile is clean)

A content store on the paint attach, the support marker for paint-2d, rows compared by `digest`, previous buffer kept
while the new one loads. A running retouch preview buffer is not replaced by an unchanged digest.

## Cost

Unchanged image: 0 image bytes, a ~150 byte entry. Painted layer: that image once per page. Reload or second page:
everything once, in 768 KiB batches, layers appearing as they arrive. A 1500×1500 photo still travels whole after each
stroke; only tiles remove that.

## Found on the way

Today's inline surface tops out near 2 MB of base64 (node budget of one surface, read from source, not reproduced), so
documents near the new 60 MiB budget would not publish at all.
Corrected below: the item budget binds first, below 1 MB.

## Budgets of one surface, verified from source (guest, 2026-12-23; calculated, not run)

U = `🧰️framework/🔨️modules/🖱️ui`, W = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🦀️.rs`,
R = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

| Budget | Value | Where |
| --- | --- | --- |
| nodes of one surface | 128 | U/🧬️contract/📏️budget/🧬️schema/🔣️.json:5, U/🧠️runtime/🧱️primitives/🗃️containers/🦀️.rs:16, 🚧️limits/🦀️.rs:23 |
| children of one node / window body nodes | 128 / 103 | U/🧬️contract/📏️budget/🦀️.rs:15,33 |
| text value, packed attributes | 512 B, 32 | 📏️budget/🧬️schema/🔣️.json:7,8 |
| one text leaf | 16 896 B (16 797 B guaranteed) | W:55, W:93 |
| items of one surface | 4 097 | U/🧬️contract/🎟️resident/🦀️.rs:19, 🚧️limits/🦀️.rs:19 |
| resident bytes of one surface | 8 MiB | 🎟️resident/🦀️.rs:11, 🚧️limits/🦀️.rs:98 |
| census price of a record | +1/2 allocation items | 📊️census/🦀️.rs:57,101; Text: 📊️census/🦀️.rs:300 |
| room a publication plans with | 7/8 of items and bytes (3 585 items) | W:714 |
| resource page / resource / content batch / batch names | 128 KiB / 4 MiB / 768 KiB / 96 | U/🧬️contract/🚚️window-resource/🦀️.rs:3,4,11,13 |
| wgpu lane validator | 4 MiB per lane, `assetsJson` included | R/…/🗣️Interpreter/🎯️targets/🧊️wgpu/🧮️render-plan-validator/🦀️.rs:31,136 |

Calculation for one full text leaf: record items 3 (node) + 1 (key) + 1 (value) + 3 (attribute backing) + 64 (32 keys and
values) + 3 (bindings backing) + 3 (children backing) = 78; + 39 (half) + 1 (attribute backing over one page) = 118.
4 097 / 118 = 34 leaves = 0.57 MB of text for the whole surface (the census is an upper bound; with the measured
allocation share of 0.17–0.35 it is about 39–45 leaves, 0.65–0.75 MB). Bytes: the attribute backing alone charges
32 × 1 028 × 3 × 1.5 = 148 032 B per leaf, so at most 56 leaves. Nodes (about 124 leaves, 2 MB) never bind.
So the inline paint surface tops out below 1 MB of base64, not near 2 MB.

## What happened to a surface over budget

It was built (the guest checked nothing), refused by the reconciler with `Credits`, reported as the shell fault
`ui.surface-render` (🔄️turn/🎨️dirty-surface-render/🦀️.rs:121) and only written to the browser console
(🖼️surface-refresh/🟦️.ts:285). The person saw nothing. Now `scene_surface_within_limits` (W:376) decides before
publishing and the window shows the EN/DE sentence `raster_surface_too_large`.

## One publication of content

Planned room 3 585 items, less the spine and the two inline lanes (about 200): about 28 leaves ≈ 470 KB, below the
768 KiB batch. Whole 128 KiB pages only, so one large image moves **3 pages = 384 KiB per publication** (small images fill
a little more). 60 MiB ≈ 160 publications, not 80. The guest already answers every named resource of one request batch in
one publication; the surface's room is the limit.

Raising it safely, in order of effect:
1. content outside the surface tree (its own frame or blob effect), so image bytes are not priced as UI records;
2. price a packed text leaf by its bytes, not 66 items for its slices (census and reconciler together): the 768 KiB batch
   and then the 8 MiB byte budget bind;
3. more items per surface (8 193): the byte budget binds at about 50 leaves, the batch gives 5 pages (640 KiB), at the
   price of resident memory;
4. without a contract change: the host splits its requests over the composite and navigator surfaces, each with its own
   room (parallel publications into the shared cache).

## Later change: content outside the surface tree (note only, 2026-12-23; nothing changed now)

A host can already read a blob by its BLAKE3 hash. React: `answerGuestBlob` reads the browser blob store by hash and
fetches a missing one (`R/🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts:36-42`); native:
`semio_framework_blob_folder::guest_read` reads the staging and mounted document folders
(`🧰️framework/🔨️modules/📁️filesystem/🫙️blob-folder/🦀️.rs:306`, served at
`R/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle/🦀️.rs:84-87`). So a lane could name
blob hashes once the guest can write them from a render or command path, which `notes-guest-blob-port-2026-12-23.md` and
`plan-tiled-switch-2026-12-23.md` show is not wired yet for raster (a guest blob holds at most 64 KiB, so an image is a
tree of blobs).

## Stroke correlation and superseded content: no contract yet (React, 2026-12-23)

Nothing is introduced, so there is nothing for wgpu to follow. Neither host can tell which strokes an image contains:
the guest publishes no press ids, `retouchStroke` and `paintGradient` carry none, and a dispatch result is not proven to
arrive after the publication that holds its pixels. React therefore holds one finished preview (the newest), released
when the layer's `digest` changes and the image is here, or on refusal.

Still open, both needing a guest change:
- Several held previews: the guest would have to publish, atomically with each document state, the press ids it has
  processed (applied, refused, withdrawn or undone). A host drops a preview once it shows an image of such a state.
- Starvation: `publish_raster_scene` inserts only current images, so a superseded reference is not served. Serving a
  requested superseded reference from the encode memo (bounded by `IDLE_ENCODING_BUDGET`), and hosts finishing the
  transfer in progress before the newest one, would close it.

## Stroke correlation contract (guest written 2026-12-23; nothing compiled or run in Rust)

Replaces "no contract yet" above. `A` = the raster subset folder.

### What a host sends
One id per finished gesture, unique in that window, 1 to 64 bytes of UTF-8 (longer ids are ignored), never reused.

| Command | Member |
| --- | --- |
| `paintStroke` | `gesture` (already sent by streamed strokes; send it on one-shot strokes too) |
| `paintGradient`, `retouchStroke`, `fillRegion`, `fillSelection`, `applyFilter`, `transformImage` | `press` |
| `magicErase` | `press` is on its payload, but the command is not registered yet; it also needs an arm in `named` of `A/✏️editor/🧵️retained-commands/🖊️pressed-work` |

The id lives in the command, the window transient (streamed stroke) and the publication. It is in no leaf, edit or history row, so no other user receives it.

### Where it is published
A new member `presses` of `documentSyncJson`, Composite windows only; present from the first render, `{}` while there is nothing to say. Both hosts read only the members they know (React `JSON.parse(…).layers/.canvas`, Rust `DocumentJson` without `deny_unknown_fields`, `paint2d_image_slots` reads `layers`).
Schema: `A/✏️editor/🧾️press-ledger/🧬️schema/🔣️.json`.

```json
{"schema":"raster.document","id":"…","canvas":{…},"layers":[…],
 "presses":{"ink":{"applied":["paint:1798:1","paint:1798:2"],"refused":["g-7"],"withdrawn":[],"oldest":"paint:1798:1"}}}
```

Keys are layer ids. Pixels and mask of a layer share one entry. `oldest` appears only once presses of that layer were forgotten (more than 256).

### How a host uses it
Keep finished previews in the order dispatched, each with `(press, layerId)`. On every publication `P`, per preview:

1. In `P.presses[layerId].applied`: `P`'s picture of that layer (and mask) contains it. Drop the preview when the surface shows the images `P` names for that layer, or newer ones; at once if it already shows them. An image still arriving means: keep the preview. A superseded `P` is as good as a newer one, since a newer picture contains it too unless that one lists it as `withdrawn`.
2. In `refused`: it never lands (refused, aborted, interrupted by another stroke, or painted nothing). Drop at once.
3. In `withdrawn`: it was applied and then undone. Drop at once. A redo lists it in `applied` again; no preview is needed then.
4. Named nowhere, `oldest` present, and the preview was dispatched before the one `oldest` names: it counts as contained (rule 1). If you no longer know the press `oldest` names, do nothing.
5. Named nowhere otherwise: still pending. Keep it.

Only your own presses are ever named: the ledger is per app instance and window, and it matches history transactions of your own commands. A navigator or a second Composite window lists none of this window's presses.

### A preview never outlives its stroke (2026-12-23; guest and native wgpu written, React: `task-react-lost-previews-2026-12-23.md`)

Guest session. `session` (16 hex digits, new on every guest start) is published beside `presses`. The first one a surface sees changes nothing. A changed one: drop every held preview and forget every remembered edit. Strokes not known to be contained (rules 1 and 4) count as lost.

Failed publication. `presses[layerId].failed` (absent when empty) lists a press whose operation ended without its pixels in the history: cancelled, faulted, refused at publication or finished without publishing. The second run that ends so lists it in `refused` instead. The signal is the release of the mounted typed operation (`watch_operation` / `operation_ended_unpublished`), which also dirties the guest UI so the publication follows; there is no timeout.

Admission. The framework calls `ArtifactApp::command_admitted(command, instance, window, operation)` (domain-neutral, default `false`) as soon as a decoded command has an operation id, so a press is named even when its operation ends in preflight or is cancelled while queued. A command dispatched in vain before it became a mounted operation is reported as ended, or with `operation = None` when it had none.

Host rules:
1. Remember each dispatched press-carrying edit (64), ticks and commit of a streamed stroke joined into one whole stroke, with the session style it was painted with (target, brush size, opacity, colour, hardness, mask value).
2. `failed`, first time seen for a press: dispatch the edit again, same press, as one whole stroke (no `phase`), once no stroke is in flight. Keep the preview. Stale publications repeating `failed` change nothing.
3. It cannot be sent again as it was (more than 2048 points, forgotten, other style): drop the preview, count it lost.
4. `refused` for a press you sent again: drop, count lost. Any other `refused` drops without a host message.
5. An edit the host cannot enqueue: drop, count lost. A dispatch turned down after it left the host (deciding edits only, no stream tick or abort) is a failure like rule 2; turned down again it is lost.
6. Lost strokes are told as one warning notice, code `paint.strokes-lost`, announced by the shell's transient notice (which announces a warning assertively): "Some paint strokes could not be saved." / "Einige Pinselstriche konnten nicht gespeichert werden."

Retry belongs to the host: the guest's copy of the command is released with the operation, the host still has it. Idempotence belongs to the guest: before a deciding command (no `phase` or `commit`) runs, the ledger refuses a press whose earlier run is still under way or whose transaction is in the history; such a command emits nothing.

Not covered: a command whose wire cannot be decoded has no press the guest could name (the host's dispatch rejection covers it). A retried stroke lands after strokes dispatched since, so overlapping paint can be ordered differently. A failed stream tick is not retried on its own.

### Superseded images
While your content requests name an image of a layer, the guest keeps serving it although newer ones exist: at most one per layer and mask per surface, all within the 32 MiB idle encoding budget. So finish the transfer in progress before requesting the newest image, and keep naming its pages until it is complete. An image pushed unasked stays while your batch names nothing of that surface. After you stop naming it, a request for it answers `gone`.

### Limits
- 256 presses per layer, 64 layers per window, 32 windows; the least recently painted are forgotten first, and a forgotten layer or window carries no `oldest`.
- The ledger is in guest memory: after a guest restart it is empty, and `session` differs.
- A press whose history row is not listed and whose operation is still mounted is named nowhere; a history edit that withdraws every leaf of its edit lists it as `withdrawn`.
- While a history draft or a past state is shown (time travel), `applied` still reflects the live history.
- `transformSelection`, `deleteSelection`, the layer bakes, canvas geometry and imports carry no press.
- A `paintGradient`, `retouchStroke`, `fillSelection`, `applyFilter` or `transformImage` with a press is committed as one tool transaction of that command (one history row, as `fillRegion` already is). Without a press nothing changes.
- A presses-only change (refusal, abort) also changes `documentSyncJson`, so a host that compares that text syncs its session once more.

## Stroke correlation: the React host half (2026-12-23)

`🖌️Paint2dHost/✍️editing/📌️held-previews` implements the rules above; wgpu can follow it rule for rule.

- A preview is `(press, layerId, target)` in dispatch order. A digest named by a publication that lists the press as
  applied covers it, as does every later named digest of that layer. It goes when a covering digest is shown.
- Until the surface saw its first `presses` member, a preview goes as soon as its layer shows other pixels.
- Superseded images: per layer or mask the host keeps requesting the reference whose pages have started, then shows
  it under the newest key (`named` keeps the newest digest) while it asks for the newest.
- React sends `gesture` on every `paintStroke` and `press` on `paintGradient`, `retouchStroke`, `fillRegion`,
  `magicErase` and `applyFilter`. It dispatches no `fillSelection` or `transformImage`.
