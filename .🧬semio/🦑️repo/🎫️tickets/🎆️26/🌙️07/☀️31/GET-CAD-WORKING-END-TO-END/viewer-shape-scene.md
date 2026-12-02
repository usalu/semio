# CAD Viewer Shape Scene

The viewer now composes its live Shape child from `ArtifactView.children` and publishes that pane's visible objects, per-object tessellated or URL meshes, transforms, and visible Shape reference planes. It uses the same scene serialization as the editor, moved into the lower-level `cad-play` module; the editor's selection and hover callbacks and gumball logic remain in the editor. A single-pane composition entry avoids constructing the other three pane views. The viewer remains read-only and has no dependency on editor interaction or typology packages.

Window and surface chrome retain their existing English and German labels. The viewer uses a neutral object color and language-neutral identifiers for generated object names; matching editor typology styling and localized generated names requires moving that taxonomy below both roles and remains outside this change.

Source tests now check composed forest instances, matching mesh IDs, no selected instances, both locale render calls, the empty document, and Shape reference filtering. They do not prove a live child override. The separate browser role journey is intended to check live child identities across role switching. Neither the source tests nor the new viewer build have been verified at the time of writing; a concurrently running hub build may have already read an earlier version of these files.
