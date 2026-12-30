# Play boot readmission

The live Hub release check starts the managed `dev-s-react-prototype` and `dev-s-wgpu-prototype` targets. Ordinary Play projects the catalog, readmits the selected closure, stages a session, builds missing boot components, and starts the renderer. The host's full session can list all admitted catalog members, while the pre-render build stage selects its boot closure.

Readmission now takes an explicit `boot` or `full` scope. Both ordinary and prepared Play launch paths request `boot`. A host boot includes its required dependencies and explicit guests without expanding the whole catalog. The `full` scope retains the host-wide closure for callers that request it.

The descriptor inspector receives the selected IDs and parses only those owners. Unrelated diagnostics do not force a describe or prevent boot. Selected stale-channel findings, their stale dependencies and exact missing descriptor leaves may be described. Selected malformed or otherwise invalid descriptors still refuse. Metadata scan errors are recorded by owner and refuse only when that owner is selected.

The closure planner now captures one inventory for both ordinary and explicitly scoped selections. This prevents a catalog rotation from combining a playground owner from one generation with component rows from another.

The final focused run `20261227T154252051Z-41170-far7b9` passed 21 tests. The language-agnostic boot vectors use an independent recursive SQLite closure oracle and cover a host with optional missing and malformed descriptors, required missing and malformed dependencies, an explicit guest, and a full host selection. The existing readmission vectors retain their independent Python oracle. The real-function inventory rotation regressions failed in `20261227T153847251Z-5141-g30s94` and `20261227T153921671Z-10504-bxtsdl`, then passed in `20261227T153931877Z-11602-rk7poh`. The optional malformed descriptor case failed in `20261227T153959947Z-16138-wihzzg`, then passed in `20261227T154019967Z-19046-wr3ijo`. A selected-ID descriptor inspection isolated a well-formed unrelated identity failure after red `20261227T154131437Z-29471-syfsru` and green `20261227T154209135Z-34636-3o9h4m`.

The independent real-worktree in-memory probe `20261227T153711719Z-90962-o1tmrs` observed that S boot selected only Space for re-description and left 76 unrelated diagnostic owners untouched. It intercepted the description step before compilation.

The metadata closure uses authored dependencies and contributions from readable descriptor JSON. A missing or unreadable optional descriptor cannot reveal a topic contribution that exists only in that descriptor. No production descriptors or mounted browser artifacts were synthesized during this check.
