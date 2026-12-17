# XLSX Qualified Publication and Undo

December 13, 2026, 20:58 CET.

The staged publication controller now takes custody of the finished worksheet, admits the original comparison leases, drives a bounded exterior and equality check, and returns the same worksheet after retiring those leases. It distinguishes a changed edit from a genuine no-op or a change outside the authorized range. The changed publication keeps its part-path capture and native frame resident together while the Store takes the exact diff once.

The undo frame now rejects a different accepted scan, cloned diff, or revision produced for another sheet before accepting the canonical inverse. The inverse captures the original address and worksheet XML under the resulting revision, including recovery when the original worksheet capture pauses. The history quote now carries the four-item forward inverse admission requirement instead of a one-item default. Genuine no-op qualification releases the private worksheet before offering a paid unchanged decision. It creates neither a diff nor an undo row.

## Verification

- **20 comparison and no-op tests** passed in `20261213T195845111Z-91531-u8icgs`. The real staged comparison controller and bounded exterior comparator ran through changed, equal and outside-range cases, plus cancellation before comparison, during alias admission and during comparison. The fixture models the Store effects. lxml and openpyxl independently confirmed no-op output and array-formula removal with an identical cached result.
- **10 publication and inverse tests** passed in `20261213T195621002Z-89861-dcjy3a`. The test drives the staged publication resident, verifies the Store-admitted allocation, and constructs the canonical inverse with the staged inverse owner. It checks same-group authority, short grants, a substituted diff, a wrong resulting revision, paused capture recovery, and a single canonical undo mutation. lxml and openpyxl read the published cell as 42.5 and the inverse payload as the original value 7. These oracles verify the assembled package, with native Store admission modeled.
- **6 resulting revision and history-start tests** passed in `20261213T195726724Z-90676-6u0gzq`. **6 history-driver tests** passed in `20261213T195752197Z-90951-t8b98w`. They cover the paid admission quote, original resulting revision and transfer to the history driver with modeled Store effects.

## Remaining release work

The live editor Store still routes array changes through cold preparation. The next integration step is a concrete native preparation joining the worksheet editor, qualification, changed and unchanged decisions, inverse, cancellation, and replay callbacks in one registered owner. Durable Hub no-op history and production compilation, mounted paste and undo/redo, and user-path performance verification remain open.

The coordinator view still showed no ready workers, and the remote endpoint returned Unauthorized. The repo operations available in this session did not expose a source-overlay build for the generated candidate slices. Work stays staged in the ticket to preserve the shared source tree and local recovery state.

See [the worksheet retirement report](xlsx-worksheet-retirement-dec13.md).
