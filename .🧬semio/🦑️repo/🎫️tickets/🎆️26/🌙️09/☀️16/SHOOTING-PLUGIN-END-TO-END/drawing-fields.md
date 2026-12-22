# 🎚️ Drawing fields: creaseAngle, intersectionLines, fillStyle, fillTones, layerMappings

Contract: `clean-drawing-contract.md`, "Drawing fields". `mergeLines` is removed from schema, plugin and request types.

## Names

| JSON / TS / GraphQL | Rust, proto | SQLite |
| --- | --- | --- |
| `creaseAngle` | `crease_angle` | `shooting_shot.drawing_crease_angle` (+ `_bits`, `_class`) |
| `intersectionLines` | `intersection_lines` | `drawing_intersection_lines` |
| `fillStyle` | `fill_style` | `drawing_fill_style` |
| `fillTones` | `fill_tones` | `drawing_fill_tones` |
| `layerMappings` | `layer_mappings` | table `shooting_layer_mapping` |

Entry type: `ShootingLayerMapping` (plugin), `IconRenderLayerMapping` (TS request), `IconRenderLayerMappingFields` and `IconRenderFillStyle` (Rust request).

Inspector fields of `patchShots`: `addLayerMapping` (value is the source), `layerMapping:<source|target|color|width|fillColor|visible>:<key>`, `removeLayerMapping:<key>`; `<key>` is the FNV-1a 64 of the source. An empty value clears an optional property.

Uniqueness of `source` is not expressible in JSON Schema; the Shooting parser, the request transport and the native export validation check it.

## Verified
- `run-typescript-suite.py`: 126 passed.
- `drawing-vitest.config.ts` (svg-export, status, request): 9 passed; export-batch: 6 passed.
- `tsc --strict` on the Shooting schema, snapshot, SQLite and icon-render request modules: clean.
- `🐍️verify-python-oracle.py`: 68/68.
- `native-drawing-fields-validation.py` (rustc, request model and validation): passed.
- `native-svg-export-isolation.py` (needs `rg` on PATH): 14 of 15; `outline_scan_and_cleanup_yield_in_bounded_steps` fails (`closing > 1`), it only exercises the linework module.

## Not compiled
The Shooting plugin crates and their Rust tests (queued `run-native-suites.sh` had not reached compilation), and the native icon export scene module apart from the extracted validation.

## For the SVG drawing work
The Rust and React exporters only had `mergeLines` removed: lines are always merged; the unmerged dedup path in the Rust exporter is gone. The line-visibility tests now compare segments, not chain strings. The new request fields are not drawn yet.
