# Mounted panel refresh trait drift

The active sealed Raster Wasm build failed with E0599 because instance render staging calls two owner-scoped panel-refresh methods absent from `ArtifactApp`. The live surface editor fixture already implemented those names, but `ArtifactEditor` and the `EditorApp` delegation lacked them too. The live repair declares both hooks with inert defaults on app and editor traits and delegates the editor app to its actual editor, preserving the existing typed panel admission and acknowledgement behavior. It also declares the fixture's previously absent thread-local panel witnesses.

The existing shared scoped-refresh CSV law exercises queue capacity, cancellation, covering scopes and acknowledgement; its independent Lodash oracle passed (20261229T224912507Z-81888-f61sz1). This checks admission behavior, not native compilation or the new generic forwarding. No Cargo was started and the sealed build does not automatically acquire these live source edits. A fresh capture and native compile are needed. No Raster implementation currently overrides the new hooks; the defaults do not assert that Raster emits a panel refresh.


## Owner forwarding law

A native integration law now invokes the real `EditorApp<SurfaceEditorFixture>` with an original operation-owner handle and the existing shared instance values. It checks owner pointer identity, wrong instance and panel refusal, retained pending scope, one successful take and no second take, and the viewer's unchanged inert defaults; the owner closes through the existing controlled test helper. The law is authored but has not been compiled or run. The previously passing Lodash/CSV test checks only admission policy, not this forwarding law. No production source or build was changed in this slice.
