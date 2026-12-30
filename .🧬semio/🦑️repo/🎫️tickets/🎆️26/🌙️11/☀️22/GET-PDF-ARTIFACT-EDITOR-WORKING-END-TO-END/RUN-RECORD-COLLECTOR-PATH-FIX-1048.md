# Run-record collector path identity

The real disk writer now binds its run-record root to the same sealed-checkout-aware runs resolver used by the recorder, passing the recovery context environment explicitly. The resolver was moved to a low-level path module and re-exported from the original module. The machine-state resolver accepts an explicit environment while preserving its existing process-environment default. Existing retention, live-process, ticket-custody, and metadata rules are unchanged.

The collector fails closed when the resolved directory is absent, a symlink, or on a different device from the pressure path (workspace when no pressure path is supplied). The implementation checks used fixtures and a static dependency scan. A full build remains pending.

The schema-first run-path fixture exercises default checkout, explicit checkout, and explicit state override. The actual recorded workspace route is also compared. Bun passed those cases plus four device/directory/symlink controls. The independent Python os.path oracle passed the three neutral expectations. These do not replace a full cross-platform build or integration exercise of actual collection.

Cache-ledger accounting deliberately remains unchanged: its persisted size records have only an area identity, and those values feed external-byte charges for CAS collection. Changing the ledger path without binding the size record to both physical path and volume could charge stale or different-volume bytes. The cache ledger can therefore still display the old checkout run-record location; resolving that separately requires path/volume-aware accounting and fail-closed invalidation of prior measurements.

Files: machine-state TypeScript and MJS resolvers; run-record TypeScript entry and new path module; Repo disk-recovery real writer; run-path schema, cases, TypeScript test and Python oracle in this ticket. No cleanup, reinstall, or full build performed.
## Local collector dry run

At 10:55 UTC the mounted source collector resolved the same recorded machine-state path as the run writer. The exact run-record collector, invoked in-process with dry run enabled, estimated 3,809,280 eligible bytes under the existing retention rules. The machine was still about 2.8 GB short of the native release disk threshold. The dry run left the underlying run files untouched and confirmed that correct discovery alone will not provide enough relief.
