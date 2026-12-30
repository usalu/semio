# UI receipt source recovery

The g1-m20 mesh read returned staging parent SHA-256 `acb7a9b8492807fafa8f9fa33bd1f14cb39690cf1bafc8c4adc6d3fe25b9ea7a` and receipt child SHA-256 `958f33a546fe2b8195ae516eb9834dfbf8de8be0e916577f6e28e2f4cdec9b26`. The live parent SHA-256 was `4a6c1b03308f57fff840c8576a0056d6d5d0333e64d353c0789679b32754d82b`; its only difference was removal of the `PreparedMeshPreviewFrameMarker` export, which is not defined by the receipt child. The live parent was preserved and the missing child was restored byte-for-byte, with exclusive creation.

A focused source reader verified all five live parent receipt exports exist in the restored child and each receipt and acknowledger implementation appears exactly once in the prepared subtree. No build was run.

## Renderer and receipt reconciliation

Graph source compilation exposed twelve API mismatches in prepared upload and present steps. The g1-m20 receipt remained identical to the recovered child; its renderer also contains independent GPU retirement-fence work, so it was not copied over live changes. The receipt now defines handoff readiness separately from publication status, exposes the acknowledger’s exact receipt identity, and retains the acknowledged page prefix on invalidation. The renderer uses the existing gesture/sample identity as its preview key/version and the existing base identity for the original mesh. The receipt test now checks the shared identity and identity components; its existing JSON fixture checks acknowledged and invalidated prefix behavior.

A focused source reader checked the handoff variants, acknowledger identity, renderer accessors, and invalidation-prefix encoding. No build was started for this change.
