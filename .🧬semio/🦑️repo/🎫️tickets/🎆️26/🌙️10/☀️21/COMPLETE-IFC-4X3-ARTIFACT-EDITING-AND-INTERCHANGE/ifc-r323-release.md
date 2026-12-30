# R323 IFC4 type material layers and AdvancedBrep cube diagnostics

The original IFC4 ceiling type #37 now exposes its authored layer set #40 through association #138. Both linked occurrences are counted. The inspector follows the source order, Plasterboard 0.0125 m then Mineral wool 0.05 m, and preserves all IFC bytes. The view is read-only. IFC4 retains a binary64 snapshot for layer numeric values, so the shared occurrence and type readers refuse negative signed zero where a nonnegative thickness is required. This covers the actual negative-underflow counterexample; authored negative zero also refuses conservatively. A value with a known nonnegative binary64 result retains its canonical numeric format. Worker responses validate canonical numeric values, tied to the exact owner and request.

The original IFC4.3 AdvancedBrep cube #181 has four authored 2D boundary polylines attached to 3D edge vertices. A localized diagnostic identifies the exact product, solid, edges and curves, and explains that preview needs a verified mapping. The generic unsupported finding remains. No geometry is published for the cube, and native bytes stay identical.

The two packages built from ordinary R322 authenticate nine files totaling 6,761,887 bytes under `1f721d06ec00f0396915ed46902302cb56a05db85118736112f81156cf4ea664`. The ten-path source plan `e41910767381a3bf8c24ab598eb6678ca828efcae190510a3e92bbf9c3d8867c` was installed after all R322 release gates passed (`20261230T062402172Z-9720-wmu33u`). The ordinary output independently matched the candidate (`20261230T062416663Z-10439-krj0ep`).

| Evidence | Managed run |
| --- | --- |
| Exact strict build, independent package closure and guarded install dry run | `20261230T061441227Z-84132-ln6svz`, `20261230T061448860Z-84545-rwjyfx`, `20261230T061448860Z-84544-civvow` |
| Combined exact Chromium, seven files covering both features, earlier edition layer workflows, keyboard traversal, beam and basin | 20 cases and 197 assertions, `20261230T061456585Z-84926-j9kdxl` |
| Exact stock Firefox verifies German cube diagnostic and unchanged original IFC | `20261230T061456578Z-84927-ex45tw` |
| Independent WebIFC confirms authentic type source, authored ordered layers and both linked occurrences | `20261230T060213179Z-46579-nyrzfj` |
| Original-derived negative thickness previously displayed as signed zero, then refused in both real worker paths | `20261230T061114311Z-74147-5ke9kr`, `20261230T061247622Z-78737-zsy235` |

[IFC4 type-layer evidence](ifc4-type-layer-report.md) · [Cube diagnostic evidence](ifc-cube-polyline-boundary-report.md) · [R322 base](ifc-r322-release.md)

Current stock Firefox also verifies the original German type scope with both source layer IDs and exact download on the combined package (`20261230T061646277Z-90140-29rmdy`). The independent WebIFC cube probe is separate from the cross-platform neutral regression and reproduced all four edge/curve pairs (`20261230T061646256Z-90138-u0678n`). Its neutral owner cases passed 3 cases and 10 assertions (`20261230T061646294Z-90141-uv8swq`).

Installed owners and message guards passed 6 cases and 75 assertions (`20261230T062427640Z-10926-9e8jg8`). The complete expanded regression suite ran against the exact ordinary build (`20261230T062427640Z-10925-gkicfm`).

The full first sweep passed 521 cases and 20,080 assertions across 307 files. Case manifest `b93b845c1726d49684040eb9fb17c3ec671a7abe26f9edb2d3741bfc262bb9f2` was verified in `20261230T063456139Z-41543-l9olq8`. Staging is `20261230T063503179Z-41805-43hfhy`; the actual Pages checkout independently matched all nine asset digests (`20261230T063511551Z-42209-fmrwsl`).

The actual Pages checkout passed 7 Chromium cases and 63 assertions for the original IFC4 layer set, both underflow refusals, cancellation, and the localized original IFC4.3 cube diagnostic with exact native downloads (`20261230T063511553Z-42210-908i53`).
