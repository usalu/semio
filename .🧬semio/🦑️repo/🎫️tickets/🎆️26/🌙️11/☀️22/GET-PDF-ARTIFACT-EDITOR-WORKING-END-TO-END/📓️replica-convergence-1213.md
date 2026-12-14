# PDF Replica Convergence Check, December 13

At 09:37 UTC, the running replica reported a fresh daemon record and a reachable coordinator. The incoming queue fell from 23,603 to 22,593 between the two samples. The coordinator origin had four pending events at the second sample. The status carried a local `converged` marker with an empty conflict list and separately showed coordinator-imposed retirement for `g1-m12`. Publication from this machine remains unverified. Read-only samples are recorded in runs `20261213T093642944Z-76497-ih6iq5` and `20261213T093735728Z-77964-zt7wfl`.

The retirement requires publish-level-2 stale-base protection. Current TypeScript and Rust source contains stale-base guards with recovery of stale bytes. The read-only audit did not establish the running daemon’s guard level or a supported handoff that would preserve both directions of writes. I preserved retirement and let the daemon continue ingesting.

At 09:38 UTC, run `20261213T093848893Z-79749-9wcqot` read back all five archives below. Integrity checks passed and all 13 files in the three source archives matched the live tree byte for byte. The conflict archive retains the seven previous losing PDF variants and their manifest. The journey archive retains eight verified exports and their result.

- [Browser and shell fixes](</Users/ueli/.local/share/semio/replica-recovery/pdf-working-fallback-20261213-0829.zip>)
- [Acceptance module fix and regression](</Users/ueli/.local/share/semio/replica-recovery/pdf-acceptance-module-20261213-0802.zip>)
- [Converged test inputs](</Users/ueli/.local/share/semio/replica-recovery/pdf-converged-tests-20261213-0559.zip>)
- [Replica conflict variants](</Users/ueli/.local/share/semio/replica-recovery/pdf-replica-conflicts-20261213-0558.zip>)
- [Browser journey and exported PDFs](</Users/ueli/.local/share/semio/replica-recovery/pdf-fallback-journeys-20261213-0831.zip>)

At 10:35 UTC, run `20261213T103522919Z-53882-u17gez` reported zero outstanding coordinator-origin events and 14,509 pending across the local incoming queue. The coordinator retirement remained active. Run `20261213T101238083Z-23499-svdkqt` verified a separate [official browser and Space recovery archive](</Users/ueli/.local/share/semio/replica-recovery/pdf-official-browser-space-20261213-1012.zip>) containing the grouped proof, Space activation evidence, passing journey, and eight PDFs.
