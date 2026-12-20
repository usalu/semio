# Replica Verification

The current native `repo replica verify` asks the live replica daemon to compare the shared tree, persisted state and folded manifest, and waits up to one hour for a report with the request nonce. The request remains present and the original command remains live; its outcome has not yet been returned. The separate `converge.json` reported `converged`, but that record does not establish that the 40,154-file incoming queue has drained or that the full tree comparison passed.
