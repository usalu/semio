# Deferred Redo Work Accounting Audit

The failed native run reached the final assertion after successful redo and restored selection. The old measurement used fuel_remaining(), the minimum of turn fuel and the bound source return budget; a debit to turn fuel can be invisible in that value. original_work_units_spent() exposes actual work, while original_turn_fuel_remaining() exposes turn-local fuel.

The regression now observes both around the one adoption call and requires the same positive work debit, unchanged original recipient, a forwarded receipt that needs a work lender, and actual encoder progress on that call. The declared topology prunes selection on undo and restores it on redo. Revalidation dispatches an interaction mutation only when persisted state changes; store identity authoring then uses the forwarded encoder.

The changed regression has not yet been rerun. The parent owns the managed native retry; no production files were modified in this audit.

## Managed rerun input proof

Session 20950 received a 3,000 MiB grant and captured 177,585 files in `sha256:d3469bcc2f187f69434563dc06b5c1abdfd2c44de211282119ef4700e3e9d480`. The active child PIDs resolved their working directory to the managed slot whose receipt names that digest. The receipt matched before and after the targeted check. The captured VCS sender, deferred reprojection caller, canonical Operation Work owner and focused redo test each matched the corresponding live file byte-for-byte. The focused test asserts that the forwarded receipt requires the adopting turn’s loan, that original Work equals the raw fuel debit, that the forwarded encoder completes progress, and that redo restores the pruned selection. The admission and runtime verdict remain separate.

## Managed compiler phase

The managed Cargo phase ledger binds request `f4f57cc187ad1597` to PID 99824. It recorded `store ready` after 2.636 seconds and `inputs begin` after 109.121 seconds. The matching process at the follow-up was runnable at 87% CPU, with 3m 8.26s accumulated CPU and 5m 27s elapsed. The managed job is still preparing compiler inputs, with no source-admission or runtime verdict at this checkpoint. The publisher, canonical wire test and editor suite retained their existing pending handles.

## Managed source admission passed

The active rerun admitted all 642 source units, 3,922 files and 85,293,646 bytes. The timing ledger for PID 99824 reports inputs ready at 459.397 seconds, graph end at 467.333 seconds, source end at 480.226 seconds, and Cargo child start at 501.343 seconds. Input preparation took 350.276 seconds. Graph planning took 7.933 seconds and source admission took 12.893 seconds. The command admitted one compiler slot. The regression verdict remains pending.

## Deferred redo native verdict

The managed focused run exited 0 on snapshot `d3469bcc2f18`. Cargo finished the prototype test target in 27m 49s. `testing_laws_unit_3::time_travel_tests_1::deferred_redo_revalidation_spends_the_adopting_turns_original_work` passed. The native census is one passed, zero failed, 36 filtered out, in 13.11 seconds. The repaired test proves that the original forwarded receipt needed the adopting lender, that revalidation ran the forwarded encoder and restored the pruned selection, and that the adopting turn paid its recorded Work from its original fuel. The wire-specific Serde test remains a separate active run.
