# Drawing export dependency declarations

The warm GIS Wasm check passed the ownership crate and found two undeclared imports in the shared drawing-to-DWG exporter. That exporter mutates polyline widths and face edge visibility on typed DWG objects. The two object model packages already existed in the Semio format workspace dependency table and in the resolved transitive graph.

Added both dependencies to the drawing export manifest and recorded the same direct dependencies in five existing lockfiles that lacked them. Parsed every affected lockfile and checked that both packages were already present and that the drawing exporter gained exactly the required edges. No package versions or exporter behavior changed. The warm locked Wasm check was restarted.

Affected lockfiles from the same write batch:
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock`
- `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock`
- `✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/Cargo.lock`
- `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock`
- `🌎️hub/Cargo.lock`

The later warm run found that `🌎️hub/Cargo.lock` had drifted. A concurrent update recorded DXF dependencies for the mesh import and export crates while dropping both drawing exporter edges. Reapplied the two edges to the latest file and verified the complete parsed lock remained identical apart from those additions.

Ran Cargo's workspace-only offline update against a generated copy using the `resolver.lockfile-path` setting. Cargo changed zero packages and left the copy byte-identical to the live Hub lockfile. The locked Wasm check was restarted. [Cargo update options](https://doc.rust-lang.org/cargo/commands/cargo-update.html#update-options).


The latest locked Wasm check confirmed both unresolved imports again. The live exporter manifest and the Hub lock no longer declared these two direct dependencies. Checked all 30 lockfiles that contain the drawing exporter. The other 29 already contained both dependency edges. Restored the two declarations in the exporter manifest and Hub lock, and compared the full parsed Hub lockfile before and after the edit. The dependency list of the drawing exporter was the only changed package record. The compiler check and combined release now need this corrected source.


The locked check later stopped before compilation because other in-progress manifests gained dependencies. Audited all 4,448 local package records in the Hub lock against their manifests. Found two missing paint model dependencies and one missing XLSX vocabulary dependency. The XLSX overlap package record already matched in the XLSX, Semio and Sourcing locks. Synchronized that exact record and the three direct edges in the Hub lock while preserving every other parsed record. Queued Cargo's offline workspace resolver on a copy and restarted the locked compiler check.


The 19:25 UTC audit found the same edges missing again before either waiting build captured its inputs. Restored the two workspace dependency entries in the drawing-export manifest and the same two lines in its Hub lock record at 19:27 UTC. Verified the complete parsed files changed only at those edges and that both package paths and versions already exist. The adjacent mesh manifests have no DXF dependency, consistent with their current recorded lock edges. The local replica conflict listing contained no current matching loss notice. [Input audit](LIVE-RUST-INPUTS.md).


## Authored source of the generated dependency region

Snapshot `2ba553c08ff7` proved that the previous lock repairs could not survive the normal build. The generated drawing-export manifest had the same missing format edges as the live manifest, because `prepareSemioConversionDefinitionV1` regenerated the region from `🧩️composition/🔗️conversions/🔣️.json`. Its local Cargo refresh then removed the two edges. The refresh also removed the documents component record because the earlier membership repair pruned that root while the source files were absent.

The corrected authority now owns the DWG object models and assigns both direct edges to the drawing converter. Reinstated both real documents workspace members. The complete independent Ajv and Rust-reference law found related drift and now passes 48 checks. BRep, CAD, image and mesh target rows match their actual format references. HTML, TSV and XLSX now name their actual owners. Document and value converters use their declared format targets and explicit local exchange support dependencies. The parent drawing converter no longer claims the PNG, SVG and XML packages that belong to its child exporters. The dependency renderer preserves validated Cargo options and feature-gating. [Conversion preparation](CONVERSION-PREPARATION.md).

The new managed regions and one artifact dependency list were checked for repeatable rendering. The targeted DWG regression reproduced the missing edges, then passed against the final authority and prepared Cargo manifest. Synchronized 41 affected package records in 30 existing lockfiles, checking that every added name already had a local package record and no other parsed record changed. The live locked Cargo metadata check is queued. The older snapshot can finish building the shared native descriptor emitter, and the final build must capture these corrected inputs afresh.
