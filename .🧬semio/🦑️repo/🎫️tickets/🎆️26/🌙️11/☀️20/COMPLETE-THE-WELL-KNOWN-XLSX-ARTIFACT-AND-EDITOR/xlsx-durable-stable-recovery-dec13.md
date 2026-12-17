# Durable XLSX Recovery With Unchanged Members

The isolated recovery candidate verifies an unchanged participant against its live Store reference, owner, generation, canonical revision, applied edit count, and revision-accumulator count. It rejects a Store with a resident private durable root. This check reads the Store envelope directly and never decodes an unchanged member's recovery Pack.

The recovery classifier runs before changed outcomes are constructed. It applies the decision when all changed roles are at their verified base frontier, returns already-applied when all are at their verified post frontier, and rejects split changed frontiers. An all-stable record is refused as a durable journal event. The separate preparation candidate provides a successful all-unchanged resolution without such an event.

The retained commit coordinator candidate uses the explicit tags to omit staging, lease publication, adoption, and clearing for unchanged roles. Its stable phase transitions require paid work. Changed members retain the existing journal and adoption machinery. The parallel DB candidate preserves the unchanged parent's prior head and chain hash, while the first decision hash still advances the WAL sequence and deduplicates replay.

Three focused Rust tests and all 27 verified-frontier tuples passed against an independent SQLite oracle in `20261213T171959051Z-41491-kqv5hg`. The fixture compiles the extracted recovery classifier, exact stable Store check and paid phase-step function with modeled Store, visibility and effect types. Rustfmt parsed the seven recovery and adoption candidate files in that run. Their staged diffs and source preimages are in ignored `durable-map-recovery` and `durable-map-adoption`. The DB and codec fixtures are independent evidence. No shared product files were applied.

The canonical enclosing record and controlled Pack integration, actual prepared binding and selection, changed-only journal/checkpoint consumers, and registered native reopen across mixed decisions remain open. The ordinary editor and browser acceptance matrix still needs a healthy build runner and verified source cut.

[Mounted grouped acceptance evidence](xlsx-mounted-group-decision-dec13.md)
