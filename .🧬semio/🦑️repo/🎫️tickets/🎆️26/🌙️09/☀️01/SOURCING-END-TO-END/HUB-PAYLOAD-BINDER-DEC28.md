# Hub payload transport binding

The worker already binds request and reject functions at startup. The document payload-transfer module now exposes that exact binder, captures the bound port per transfer, delegates requests and terminal batch rejection to it, and removes direct hub-session and hub-ack runtime imports. Existing space binding, status, socket identity, pending-batch guard, pause and wire encoding remain in place. The worker request port supplies its existing document abort signal and timeout.

A neutral payload fixture and focused Vitest exercise bound request routing, terminal rejection of a current batch, no rejection or send after the batch retires, and successful encoded frame send. Repo-managed light Vitest passed one test. The Sourcing browser source linker passed 2428 modules with zero problems. No TypeScript semantic check, native compiler or browser was run.
