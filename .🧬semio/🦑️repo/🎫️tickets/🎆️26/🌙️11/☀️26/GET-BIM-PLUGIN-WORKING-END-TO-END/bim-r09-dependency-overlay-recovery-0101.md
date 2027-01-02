# r09 dependency overlay recovery

Run `20270101T045614832Z-82352-lqynbc` stopped before producing a candidate source receipt. The frozen source records `🌎️hub/node_modules` as a symlink to the captured dependency provider, while the repository's private build overlay had populated that path as a real directory. The old capture helper rejected it to preserve the directory.

Assembly and later source-layer captures now temporarily move aside a physical node_modules directory or differing link inside the exclusively held overlay, install the exact frozen link text, and restore the original entry after capture. Regular files and symlinked parents are refused. If the temporary link changes unexpectedly, the parked entry is retained for recovery. No provider data or accepted lock receipt is altered.

Run `20270101T045901299Z-88299-iw7sqk` passed 20 tests and 129 assertions. The new native snapshot fixture checks the exact digest and saved link text, then checks that the original physical directory survived both successful capture and a thrown capture callback. The guarded retry `20270101T045909792Z-88579-e77rvy` uses the same accepted lock report and the same r09 selection.

A second rollback fixture proved that a regular file at a later dependency path is refused and an earlier parked directory is restored. The ledger run `20270101T045935012Z-89490-fqwsoc` passed 9 tests and 36 assertions. The retry process and continuation lease were both live after the previous run terminated.
