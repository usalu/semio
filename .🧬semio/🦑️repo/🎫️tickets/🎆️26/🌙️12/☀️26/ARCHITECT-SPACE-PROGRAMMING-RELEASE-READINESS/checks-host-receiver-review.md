# Scoped host receiver static review

The initial review found callback-under-reply-lock and lock-contention-as-fatal paths. The owner changed the reply path to move the original response into controlled custody under paid work before invoking the callback, made contention pending, and added authored lock-held regression coverage. The owner also changed `is_disconnected` to wait for the full controlled retirement frontier. The revised Rust has not been compiled or run.

A distinct scoped-issuance blocker remains with the owning agent: `wake.clone()`, a hash vector and the shared reply Arc are created without an observed original allocation marker while a fixed capacity is posted. Arbitrary Waker clone behavior is not inherently allocation-free. This review did not edit host source and does not certify issuance, host correlation, durable receipt, or end-to-end publication.
