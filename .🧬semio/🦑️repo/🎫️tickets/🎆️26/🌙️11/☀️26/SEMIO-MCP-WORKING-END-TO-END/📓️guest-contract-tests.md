# Guest Contract Test Investigation

The traced run reports three failures. Actor fixed receipt read mapped malformed headers through a dynamically formatted diagnostic, allocating on an error path required to be allocation-free. The decoder now returns its original literal error directly.

The publisher failure test assumed the next admission after a limited first call immediately reaches the injected publisher failure. Admission can yield during the preceding Core-wire delivery; the fixture now drives pending admissions until it observes the same injected failure, preserving the capacity, fault and retirement assertions.

The retried admission funding-search test creates a fresh OriginalActorGuestEntry each iteration and continues or breaks while the context, pending header and failure may still be owned; its Drop invariant correctly panics. A full fix must retire each trial using its actual receipt, handback and accepted failure before dropping, or construct one funded deterministic scenario and fully retire it. That is not yet implemented.

The requested untraced cargo test is blocked waiting for the shared generated target artifact lock; contractfix.log records the wait. No passing result has been observed.
