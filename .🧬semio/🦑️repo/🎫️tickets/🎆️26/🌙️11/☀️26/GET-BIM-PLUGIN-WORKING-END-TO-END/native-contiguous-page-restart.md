# Native contiguous page restart

The held `bim-native-tagged` and prior live source loader had identical SHA-256 `dd0db7e20de05095e24f6449ac67e813b901f41670cfcdd160fecfe078dda62c`. Runtime returned only `WrongResult`; no existing event proves which refusal branch fired.

A concrete multi-page defect is present: the invocation restarts by retiring its previous result across paid turns. After the old result becomes absent, the invocation remains acknowledged until the restart is issued. The former contiguous pump requested `Page` status again before re-entering the restart, so it refused this normal intermediate state as `WrongResult`. A 823,117-byte descriptor takes multiple 16,384-byte pages, making the defect relevant to the observed boot route; this is source-based attribution rather than a captured branch witness.

The live source replaces the existing consumed scalar with explicit `AwaitingPage`, `Consumed`, and `Restarting` stages. A validated non-EOF page enters Restarting; later turns continue the same paid restart even when old status is absent. Outside Restarting, a missing status still refuses. Existing borrowed error display now includes bounded typed mode, stage, status, acknowledgment and scalar extent data, with no payload.

The language-neutral fixture describes a 16,384+1-byte stream and status/stage cases. The new native tests exercise the real old-result-retired frontier and error diagnostics. Pinned rustfmt parsed source and tests; an independent Node oracle validated page splitting, stage cases and the diagnostic fixture. No Rust build or test ran. The earlier interrupted construction-frame cancellation limitation remains separately documented in `construction-cancellation-recovery.md`.

The owning draft-07 source fixture schema now requires and defines the restart and WrongResult diagnostic cases; its SHA-256 is `9066741185023f755ee443b00c7a4a6edb63e622fdc88929c59f628d8584e821`. Independent Ajv validation accepted the actual fixture and refused seven missing, altered and unexpected-property examples.
