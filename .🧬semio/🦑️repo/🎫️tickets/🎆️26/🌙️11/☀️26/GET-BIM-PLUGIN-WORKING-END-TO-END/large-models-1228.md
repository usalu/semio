
## Drawing: what the plan, section and sheet windows send (design)

Cause. One surface takes 4097 items, 128 nodes and 8 MiB. The plan and a sheet without underlays send their layer lane inline, so the drawing itself is the surface. The 3 MiB view budget (`seen`) is above what a surface takes (about 2 MiB in 16 KiB leaves).

Design.
1. One choke point, `render/underlays::publish`, for plan, section and sheet (and the viewer plan).
2. A layer lane over 256 KiB, for a host that fetches content, goes out as a content manifest (`CanvasManifest`): the surface carries one small entry per chunk of 8 to 32 KiB, the host asks for chunks it does not hold, and only chunks the last change made are sent unasked. Records are the groups, named by record id, so an edit changes the chunk of that record. Small drawings stay inline as before.
3. The instance keeps one manifest per window and body, so an unchanged chunk is neither hashed nor sent again.
4. The view cut and level of detail (`seen`, by a quantised sight) stay as they are: a pan or zoom inside the margin gives the same records, so the same manifest, so nothing to send. Picking, snapping, hover and annotations read the full linework (`StaticLayer.linework`), not the cut.
5. A window whose drawing cannot be built shows a notice in English or German instead of failing the refresh.
6. Sheets and exports are not cut.

### Drawing: what is in NEXT (wasm component check passed 2026-12-29; native tests queued as ntestdraw2.log)
- `render/underlays::publish` takes the window's `CanvasManifest`; over 256 KiB a content host gets chunks, else as before. `record_groups` splits the layer lane by record.
- The instance keeps one manifest per window and body (`with_manifest`); plan, section and sheet publish through it. The viewer plan publishes over a fresh manifest, so it resends its whole drawing on each change.
- A plan, section or sheet body that cannot be built shows `window_undrawn` (English, German).
- Law: `gestures` unit `a_drawing_of_any_size_is_one_small_surface_and_one_edit_sends_one_chunk` (400, 12 000, 30 000 records). It works on synthetic records at the publication point, not on the x30 and x76 models.
- Not done: view culling below the 3 MiB budget (bytes grow with the model up to 3 MiB, then with the view); hatch and text simplification below that budget; a browser check of pan and zoom flicker.

### Audit 6: touch cancel in 3D (in NEXT)
- Host: `worldPointerCancel` when a sent press is cancelled or a second finger lands, for a scene that declares `engagementCancel`. `engagement-pointer` 19 pass; the two new cancel cases fail without the dispatch.
- BIM: command `worldPointerCancel` (drops the gesture), declared by the 3D window when a drawing utility is armed. Law in `gestures` unit, not yet run.

## Drawing: the open points (2026-12-29)
- Culling: `seen` now keeps only what the view touches also under the 3 MiB budget; level of detail stays for over budget. The navigated view is three half screens of margin (was two), since the guest assumes the screen size. Selection marks are still built from the whole drawing.
- Viewer plan: cuts by its camera once navigated (the layer key holds the quantised sight) and keeps one chunk manifest per window.
- Real models: the street generator moved to `📐️large-models/🏘️street`; law `a_street_of_thirty_and_seventy_six_houses_draws_and_a_close_look_costs_what_it_shows` in `gestures` unit.
- Views nobody shows: the windows send only what the host asks for and demand only their own view. The background analysis still computes every plan view and sheet; that part belongs to the large-model agent and is open.
- Native tests of the culling law, the street law: not yet run.

## Drawing: the three failures of all6 (2026-12-29)
- Lane index (55 419 bytes at 30 000 records): over 128 chunks the manifest lane names index pages of chunk entries (`CanvasManifest`), and the host opens them (`canvas2dManifestChunks`, `surface-views`). Host test `manifest-index` 4 pass.
- Close look growing from x30 to x76: the street generator left objects with a `z` in place, so every copy's cable tray lay on the first house. They are moved now. Selection highlights are built from what the window looks at.
- Release law: a release whose tool ignored it erased the pointer's snap name (`self.hit` was overwritten with nothing). It keeps it now. The law compares what a person sees (marks, running, surface, text edit, underlay), not the probe, which holds minted ids and is recomputed on the next pointer move.
