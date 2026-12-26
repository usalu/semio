# CAD native construction-plane and layer-lock verification

The two integration laws are `view_model::look_at_construction_plane_writes_only_the_invoking_window_config` in `cad_editor_view_model` and `visibility_and_clipboard::layer_locks_make_annotations_and_construction_planes_read_only` in `cad_editor_commands_engagement`. Both targets belong to `semio-s-artifact-cad-cad-editor`. The construction-plane law checks dispatch ownership and the exact invoking window. The layer-lock law checks that annotation and plane properties become read-only under a locked layer.

The repository's test-file dry run `20261226T151634647Z-66853-sn36l1` resolved both suite files to native Cargo integration targets. The fleet rejects `test-rust` as a declared remote operation. A mesh read confirmed matching SHA-256 values for both test source files and the construction-plane command on `g1-m08`. That worker's readiness check still refused dispatch because its overall replica was catching up. The platform inventory showed the only Linux and Windows workers offline.

The bounded two-suite fleet action `20261226T151715647Z-68008-cd5k2u` selected `g1-m02`, which has a warm native store compiler cache and about 25 GB free in the current inventory. The action upload timed out at its 60-second limit while **checking content**. The worker did not start either suite. This is the same dispatch stage that blocked the earlier attempts on `g1-m11` and `g1-m21`.

The latest local check showed about 15 GiB free. A previous local retry had already failed admission for a 4,096 MiB compiler lane at 15,056 MiB free, so this verification left the local compiler idle. No warm compiler data was removed. Either the fleet content check must complete on a ready checkout, or the local host must admit the shared Cargo lane before the native results can be recorded.

One shared Cargo invocation can run both laws when a ready worker or local lane is available. The filter `construction_plane` matches the two intended integration tests across the selected targets.

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test \
  -p semio-s-artifact-cad-cad-editor \
  --test cad_editor_view_model --test cad_editor_commands_engagement \
  --locked -- construction_plane
```
