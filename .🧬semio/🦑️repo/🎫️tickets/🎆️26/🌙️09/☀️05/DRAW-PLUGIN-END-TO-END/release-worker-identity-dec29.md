# Release worker identity

Release version now hashes the kind, published inventory, and SHA-256 of the exact generated worker body after its manifest prefix. The independent Pages verifier checks that the worker prefix contains the exact accepted manifest and recomputes the identity from the shipped body. The v1 manifest shape and promotion receipts are unchanged.

Before the change, both the staged release identity assertion and independent verifier rejected the new expected formula. Afterward, 17 release and offline-worker tests passed; the independent Python verifier test passed with worker-only identity changes, worker-body and prefix tampering, and shared Unicode vectors. The worker source was not modified for testing.
