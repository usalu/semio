# Selection-outline schema freshness

Renderer graph failure 22129 reported that the scene lane test could not load `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌳️selection-outline/🧬️.json`. At 21:15 UTC the live path exists, with modification time 21:13:13 UTC and SHA-256 `aebf92baac7ffe52d3dd4596f3981cbbb58733e46988323281c3cc366faf9f06`. Its schema describes the outline and mutually exclusive action-based and domain/granularity/keep paging forms consumed by the focused Ajv test.

The managed source snapshots `2ba553c08ff7` and `dc51712c2ee1` do not contain this schema. In particular, the latter predates the schema file and therefore cannot supply it to an operation bound to that source cut. The observed sequence is consistent with the schema arriving in the live worktree after capture; the precise input root of the failing graph operation was not independently inspected. A retry must use a fresh graph/source selection that includes the live file.

The file was not edited in this investigation. The coordinator is running the focused Ajv test and retrying the renderer group.
