# 🔁️ Arming a tool replaces lanes instead of re-encoding the scene (item 15)

`scene-lane-arm-1223.patch`: **not applied, not compiled, no test run.** `rustfmt --emit stdout` parses every changed Rust file, both JSON fixtures load, and `patch -p1 --dry-run` is clean on the live tree and on `~/.frz/bim-1223e` (one patch for both).

## Change

- `PreparedScenePages::with_lanes(replaced, respine)` (plural form of the proposed `with_lane`, so one call clones the pages once): encodes only the replaced lanes, keeps the other texts, digests and the content.
- `SceneDoc::relist_lane` rewrites the spine manifest entry (length, hash); implemented for `World3dScene`. Other scene kinds keep the default, so `with_lanes` refuses them.
- `scene_pages_patched(lend, window, key, patch, build)`; `scene_pages_once` is it without a patch. `ScenePageSlots::reuse` became `claim`; new `keep_patched`; `ScenePageCensus` gains `patched` and `lanes` (lanes encoded).
- BIM editor world window: `SceneKey` lost `armed` and `cycles` and normalises camera and `framed`; those form `ScenePose`, `SceneStamp` is both, `world::pages_posed` patches.

## Wider than "only `armed`"

Arming in a window nobody framed also flips `framed` (the view is held), which would still have rebuilt everything. So the pose includes it:

| change | lanes encoded | spine |
|---|---|---|
| arm or disarm, framed window; Tab target | selection | manifest |
| arm or disarm that holds or releases the view | selection, fit | manifest, camera |
| camera of a framed window | none | camera |

Still linear, without encoding: releasing the view reads the visible solids for bounds and camera; the patched pages copy the unchanged lane texts.

## Tests (written, not run)

- Framework `replacing_lanes_encodes_only_them_and_matches_a_fresh_split`, fixture `🔁️scene-patch.json`: lanes, segments and publication equal a fresh split.
- BIM `a_moved_pose_encodes_only_its_own_lanes_and_publishes_what_a_rebuild_publishes`, fixture `poses` in `🗃️scene-keys.json`: counts lanes and compares with a full rebuild. Without the change neither compiles (`lanes`, `patched`), and arming would count a build.
- The rebuild law no longer lists `camera`, `framed`, `armed` for the world window; `poses` covers them.

## Open

- The viewer's world window has its own key and is unchanged.
- The crate size limit (262,144) was not measured; the BIM package was at 253,531 and this adds test and source text.
- No third-party comparison was added; the oracle is the full rebuild.

Run after applying: `repo cargo test` for the plugin SDK crate (`scene_resource`, `kept_pages`) and `-p semio-s-artifact-bim-model-v1 --lib` (`prepared_scene`, `moved_pose`).
