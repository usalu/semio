# Twelfth release Hub lock parity

Capture `a2701e2ee44b7e0a8d1037179e8e1fc7cecaccea97ecf72075666cae5e74d51f` refreshed the Hub lock before compilation. A normalized comparison found five added local dependency edges across three existing package records. All three live package manifests were byte-identical to their captured copies and declared the new edges under production dependencies.

| Package | Added dependencies |
| --- | --- |
| `semio-s-artifact-block-3d-editor` | `semio-framework-hash`, `semio-framework-replication`, `semio-s-artifact-stdio-gltf-model` |
| `semio-s-artifact-puzzle-3d-io` | `semio-framework-replication-mutation` |
| `semio-s-plugin-block-exchange` | `semio-s-artifact-stdio-gltf-model` |

The verifier confirmed identical package identities, versions, and non-dependency fields, plus the absence of removed edges. It rechecked the live bytes immediately before replacing the Hub lock and verified byte parity afterward. The manifest comparison is in run `20261228T153723232Z-77986-elxk5x`, and the guarded synchronization is in run `20261228T153946410Z-84997-me8n4p`. The current release kept its existing frozen source.

### Standalone S workspaces

The same verified manifest additions were absent in nine other live locks. The S root, Block's three artifact workspaces and bridge, and Puzzle's three artifact workspaces and bridge now carry each relevant addition. For each file the verifier confirmed that every dependency was an unconditional local path from the actual manifest and existed under a unique identity in that lock. It confirmed the normalized TOML was unchanged apart from those edges, compared the live bytes immediately before replacing each file, and reread the result. The Hub lock required no further change. Receipt `20261228T155657189Z-44133-0j14t4`. No version changes or new package records were made.
