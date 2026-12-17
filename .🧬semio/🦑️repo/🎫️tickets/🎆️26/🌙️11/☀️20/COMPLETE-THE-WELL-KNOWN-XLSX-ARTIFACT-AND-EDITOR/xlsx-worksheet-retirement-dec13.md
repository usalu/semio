# XLSX Worksheet Retirement

December 13, 2026, 20:47 CET.

The staged mixed-paste lifecycle now has a paid shutdown fence and a teardown sequence for completed and cancelled edits. A pending original copy response blocks that fence until its owning action has settled. The sequence retires any prepared cells and authored row, then the active row or sheet boundary. A live row retains its continuity repair owner until cancellation finishes. The remaining repair, journals, ordered index, placement cursor, private worksheet and storage allocation then retire in order.

The occupied scalar adapter passes the exact displaced or uncommitted cell to its retained close owner. The vacancy adapter fences the stable writer slot and retains the original work identity across node retirement, scalar release and fence release. The missing-row adapter returns either its uncommitted output or its empty author after handoff. Each native adapter keeps the original close loan through pending recovery.

## Verification

- Twenty-three worksheet and storage tests passed in repository run `20261213T194424117Z-80907-ndzo0b`. The real staged teardown selector and storage/row/repair orchestration exercised full shutdown after a frozen worksheet and cancellation while an original row boundary still owned its repair. The fixture models some leaf owners and the copy close. lxml and openpyxl independently confirmed five frozen worksheets.
- Fourteen occupied and two selected vacancy integration tests passed in run `20261213T194707654Z-82886-23nuio`. The occupied test includes a modeled two-call original close with recovery on the same loan and zero new Work. The vacancy tests exercise the fenced scalar and missing-row adapters with the staged placement, author and journal code and modeled effects. The inactive legacy fixture tests were filtered in this run because they use the earlier unfenced writer interface. The independent lxml and openpyxl checks verified typed values, formula and metadata preservation where expected, and untouched neighboring cells.
- Separate agent fixtures exercised four vacant custody cases and two authored-row retirement cases, including modeled native birth and recovery. See [vacant retirement](🗑️generated/store-array-vacant-retirement/README.md) and [the missing-row retirement source](🗑️generated/store-array-missing-row-retirement/retirement.rs).

## Release boundary

The worksheet controller now has the dependencies needed for its decision and close phases. The concrete production Store branch still needs to connect the frozen worksheet to publication and inverse, drive original loan and pending recovery through the real Store frame, and commit an unchanged decision in Hub history. The tests use modeled allocation effects and cannot prove that the real Store admits the controller or that mounted paste and replay meet the performance target. A mounted build, editor undo/redo and independent workbook reopen remain required.

See [the mixed-paste controller report](xlsx-edit-controller-dec13.md).
