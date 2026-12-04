# Metal Native Acceptance

The original `full-d1203-native-editor-target-split-metal` owner exited 1 before Cargo execution: after the edit-health wait, the scheduler lost the runner (reference 4332cbf2), on held source d0f06fbf3483. The serial owner continued to the Robotic extension. Existing fleet/local extension controllers are failed or gated, and no active Metal lib owner was found.

One fresh managed retry uses `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked -p semio-s-plugin-process-metal --lib`, session 77620. Its log and terminal status are in generated `metal-native-locked-v2`; verdict pending.

The first retry v2 mistakenly used the root workspace, which excludes Metal. It was terminated during source capture before Cargo (exit 143, cancelled-wrong-workspace). The corrected v3 owner uses `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path ✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.toml -p semio-s-plugin-process-metal --lib`, session 99913, with distinct generated log and terminal status. Verdict pending.

The correctly routed v3 snapshot failed with snapshot-base-lock-busy and fell back to the live tree; it was stopped before Cargo, exit 143. The v4 owner waits for Bridge capture PID 29478 to exit before launching with SEMIO_SOURCE_SNAPSHOT_MODE=on and SEMIO_SOURCE_SNAPSHOT_FRESH=1, correct Metal manifest and --locked; session 92907, generated metal-native-locked-v4 receipts.

Bridge sealed source while v4 waited for its entire PID lifetime. The v4 wait-only owner was stopped, exit 143, before Cargo; Bridge was not touched. One strict corrected v5 uses the same locked Metal manifest and both fresh snapshot environment settings, session 2734; generated metal-native-locked-v5 receipts are pending.
