# Cargo Closure Input Identity

The closed workspace digest previously included the generated workspace manifest, pruned seed lock and directory chain, but not the manifest closure's admitted inputs. A package manifest could change an edge while the selected crate roster and seed lock remained unchanged; a previously settled marker could then select a lock that had dropped that edge.

The v2 identity now includes the canonical, path-sorted full set of `ManifestClosureV1.inputs`: read manifests, absent ancestor manifests, and member-glob listings with their digests. Including the complete admitted set is conservative and preserves the dependency-discovery evidence. Existing cache artifacts were not edited or removed by hand.

The existing neutral test first reproduced equal digests for changed manifest bytes (`20261220T105213548Z-2328-v6guxu`). The expanded schema-validated fixture now models an unchanged seed and roster with an added direct edge; its private pre-change projection settles without the edge, while the new identity materializes a distinct projection containing it. SQLite independently checks the edge text. Both focused tests passed, 15 assertions (`20261220T105520968Z-6220-ak69pb`), including stable identity under reordered inputs.

A pure probe for the actual CAD package using the production `tests: all` closure gave digest `4f090addb1...` and its pruned seed contains `semio-framework-value-paged-text` (`20261220T105426116Z-5158-q9tpk7`). This does not prove a settled Cargo projection. A direct unissued `closePreparationV1` attempt reached new materialization but returned `full/lock` when compiler ingress refused its unissued context (`20261220T105303161Z-3410-t2i3kh`); the managed browser path must perform the actual settlement.
