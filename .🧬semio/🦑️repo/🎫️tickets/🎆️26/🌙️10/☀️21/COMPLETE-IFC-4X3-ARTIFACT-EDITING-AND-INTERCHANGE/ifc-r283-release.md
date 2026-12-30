# R283 signed IFC4 area editing

Users can edit a private IFC4 occurrence area in its native project square metre unit. The retained model's `Footprint` property #1196 changed from `IFCAREAMEASURE(0.09)` to `IFCAREAMEASURE(-25.E-1)` through the English and German editors. Exact native downloads, Undo, Redo and fresh local draft replay verify the source token, its wrapper and its unit. Ambiguous project units, explicit property units, shared ownership and prefixed area units remain outside this capability.

WebIFC independently verified 1,218 source records, with only #1196 changed. Chromium and stock Firefox produced the same native download SHA-256 `82bf40ebcbb0bf032dfb7b654f687685b06b359755417f44367a4a605d4b082f`.

| Evidence | Managed run |
| --- | --- |
| Original authentic property unsupported | `20261230T000606130Z-70726-p4kj7j` |
| Exact Chromium area, length, ratio, Count and draft, 10 cases and 84 assertions | `20261230T002209118Z-8501-ne3k2d` |
| Stock Firefox 162.0.1 German area, locale switch and exact native history | `20261230T002212563Z-8642-3x2ft3` |
| Independent WebIFC | `20261230T002046265Z-5631-wv5tdb` |
| Ordinary length parity after the shared unit refactor | `20261230T002311670Z-11246-1auiuc` |
| Ordinary strict TypeScript and independent package match | `20261230T002302886Z-10868-laatsh`, `20261230T002313013Z-11296-ru56e6` |
| Pages stage and independent comparison | `20261230T002318246Z-11480-aweqyq`, `20261230T002322161Z-11624-8z3og2` |

The R283 inventory is `b2783409c0b69aeceaad2da31104c7290fad8a8a990f21669323c11ebe5565f5`, eight files and 6,660,597 bytes. The local Pages checkout is verified for the user's commit and push. The complete exact suite across 219 registered files started under `20261230T002303095Z-10870-fboh78`.

[Authentic property discovery](ifc4-area-discovery.md) · [Full preceding Chromium suite](ifc-r282-release.md)

The full exact Chromium sweep passed 288 cases and 2,918 assertions across 219 files. Batch `20261230T002303095Z-10870-fboh78`, independent terminal receipt verifier `20261230T003207810Z-35137-vla0ib`, case inventory `d85729f8e4a4ab87e43ca13f335da6a3e057c5470218c9ed31571f8477cf183d`.
