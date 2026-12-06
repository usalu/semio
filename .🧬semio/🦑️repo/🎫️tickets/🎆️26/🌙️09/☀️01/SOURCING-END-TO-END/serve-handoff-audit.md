# Sourcing Serve Handoff Audit

The active sourcing prototype lease recorded owner `a1f3bb0jk1n`, PID `81747`, port `58785`, state `serving`, and start time `1796494085392`. The fresh launcher shares the same session identity.

`ServeScript` claims an instance after preparation and immediately returns when a live PID already holds it. The claim checks PID liveness, not process birth or source generation; it does not wait for a handoff. Release checks the holder PID and runs on exit and in the finally block.

Allow preparation to finish and observe reuse before stopping the verified old owner. Confirm the old PID and lease have gone before rerunning the launcher. A separate agent session can start an isolated instance, with separate session-scoped data. No supported PID-specific stop command was identified in the inspected CLI help.

The lease contract should identify process birth and source generation and provide a controlled, generation-aware handoff; PID-only liveness can confuse PID reuse and reuse an older generation.
