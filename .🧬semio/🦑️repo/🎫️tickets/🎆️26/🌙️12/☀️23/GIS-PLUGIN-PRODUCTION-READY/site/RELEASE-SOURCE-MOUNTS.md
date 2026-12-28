# GIS and Stdio release source mounts

At 23:07 UTC, the ordinary local library manifest walk found 1,045 candidates reachable from the GIS and Stdio component roots. The canonical Rust source reader visited 8,823 source and embedded input records across these libraries and found zero unresolved source mounts with the advisory browser cfg and package default features.

The walk reads path dependencies directly and includes selected conditional dependencies for an advisory pass. The complete managed Cargo admission still resolves actual target configurations, feature unification, host/build dependencies, compiler-generated inputs, source budgets and immutable custody.

The focused mount check previously reproduced the older immutable snapshot failure for the paint model. The same source reader admitted the corrected live paint model and its seven files. The broad advisory check ran against the live checkout.

```sh
repo tools exec --light python -- -I <ticket>/site/release-source-mounts.py
repo tools exec --light bun -- <ticket>/site/release-source-mounts.ts
```

At 23:16 UTC the same check passed on the actual frozen release input at `f369ffcdebdd`: 1,045 candidates, 8,823 source records and no unresolved mounts. The preceding emitter's retained set covers 2,579 workspace source inputs. Comparing its retained digests against this frozen root found four genuine changes in the plugin manifest and directory client/identity sources. The managed command began a new native emitter prerequisite as required by those inputs.

At 23:27 UTC the reader also counted bytes, files and active lines for the same advisory closures. GIS and Stdio remained within the default per-library ceiling except the DWG records reader, which uses 4,540 active lines, seven files and 243,289 bytes. The exact frozen package and library identity have an authored 5,248-line ceiling with the standard 32-file and 262,144-byte limits. This confirms the known advisory closures fit the applicable source ceilings. Actual Cargo feature and unit admission remains in the managed release.

At 00:08 UTC, the same advisory reader checked the live Surface and NodeGraph renderer component roots using the browser owners' `wasm32-unknown-unknown` target family. It saw 457 library candidates and 2,642 input records, with zero unresolved mounts and zero closures above the default ceilings. Both builds still need real compiler and wasm-bindgen execution through the queued managed producer.

```sh
repo tools exec --light python -- -I <ticket>/site/release-source-mounts.py . renderers
repo tools exec --light bun -- <ticket>/site/release-source-mounts.ts
```

At 08:53 UTC the relocated advisory source reader walked 1,046 reachable local libraries and 8,809 records against the current protocol 28 checkout. It reported no new size violation after the store split, apart from the DWG records reader’s existing authored line-limit exception. It exposed two additional unresolved glTF source mounts in `semio-s-artifact-stdio-gltf-model-snapshot` (`meshopt`) and `semio-s-artifact-stdio-gltf-mutations-mut-any-11` (`change_material_name`). Both module declarations are also present in the last frozen input. The advisory pass does not replace exact managed feature admission.

After recovering 22 exact glTF source inputs from matching replicas, the 08:58 UTC advisory pass read 8,857 source records from 1,046 reachable local libraries with zero unresolved mounts. The existing DWG line exception remains the only entry above the default ceilings. The store engine is below its original byte limit. [Peer digests and recovered paths](GLTF-SOURCE-RECOVERY.md).

## December 28 live recheck

The canonical Rust source reader scanned 1,055 candidate production library mounts and 8,948 inputs after the table and EPW recovery and the initial map split. It reported no unresolved source inputs. The map editor was below the default ceiling. At this snapshot the terrain editor and terrain inferences were still being split. The remaining DWG records owner has a separate authenticated ceiling. This advisory uses declared default features and a WASI preview 2 target. The build remains the authority for feature-unified source closure and Cargo compilation.

The next scan covered 1,057 production libraries and 8,950 inputs after the terrain overlay and snapshot splits. It found zero unresolved source inputs and no GIS unit above the default ceiling. The sole recorded exception is Stdio DWG records, whose existing limit is separately authenticated. The Hub and terrain workspace limits now both pass; the full held Cargo check and the terrain editor host-test unit are separate gates.

A separate manifest walk found 29 GIS production libraries and 120 declared GIS-to-GIS edges with no cycle. The scope was the production source scan after the map transfer, terrain overlay, and terrain snapshot splits. This walk checks local declarations in that captured graph. Feature resolution, integration targets and linking remain Cargo checks.

The live source advisory following the contour split scanned 1,058 libraries and 8,952 inputs. It again reported no errors and only the authenticated Stdio DWG exception. The terrain editor's final test closure is 3,984 active lines and 238,558 bytes; the contours and public contract tests remain registered. See the [editor boundary record](../gisterrain/editor-host-boundary.md).
