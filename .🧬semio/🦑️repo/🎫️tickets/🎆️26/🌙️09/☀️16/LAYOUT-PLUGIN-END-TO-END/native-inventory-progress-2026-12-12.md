# Native Inventory Progress Coalescing — 2026-12-12

The signed source-cut build repeatedly published identical zero-elapsed cargo foreign-source and target-recipe inventory activity. Both now use two exact resource/mode slots in the existing bounded process presentation coalescer. Its five-second window retains the latest row per slot and flushes at boundaries. The producer still calls publish, checks its lease and yields at the same cadence; provenance and the separate structured cargo source-admission records are unchanged.

The language-neutral fixture uses the exact observed workspace-root and dev:playground:source-cut frame and is checked against the existing independent SQLite presentation oracle. The real Original-control test delivered 202 publish callbacks and 202 yields, coalesced 200 inventory events to at most three presentation rows, and retained both structured source-admission rows. Four targeted scenarios and 680 assertions passed with repository-managed Bun in run 20261212T071430485Z-83739-d4zbi5. No native build was launched. A currently running process must use a later promoted repository snapshot to see the change.

## Build Authorization Source Counts

The managed launcher build printed a separate path row for each of about 2,840 source modules loaded by the authorizer bundle. The producer now reports the count of distinct loaded files through a declared tooling activity. The process writer coalesces that one activity in its existing bounded five-second window, shows localized file counts, and flushes the latest count at the boundary. The producer still publishes and yields after each admitted load. It keeps the exact loaded-path set for source custody.

The JSON fixture reproduced three displayed rows where the work should expose its first and final counts (20261212T093709282Z-7476-rdql3q). After the change, the four focused scenarios passed with 690 assertions, including the independent SQLite writer model (20261212T093750136Z-8355-bherle). The launcher command already underway retains its captured reporting code. Reduction in that exact managed production route remains to be measured on a later invocation.
