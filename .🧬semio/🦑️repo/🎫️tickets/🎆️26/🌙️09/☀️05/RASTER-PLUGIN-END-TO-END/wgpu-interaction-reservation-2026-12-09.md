# WGPU Interaction Reservation

The retained wasm build failed with E0599 at runtime-apply because `cancel_interaction_reservation` was gated to native or test builds, while deferred admission refusal calls it on wasm. The method only updates the target-neutral in-flight counter; it is now available on every target.

Deferred work can have no next item while its original or cancellation state still needs cleanup. That path now cancels its previously acquired reservation before returning the interaction, preserving mailbox capacity and custody accounting.

The existing mailbox-core unit test `rejected_interaction_submission_releases_only_its_reserved_slot` checks cancellation, retained ready work, and underflow refusal. The shared mailbox admission fixture separately covers reservation ownership. Neither validates wasm compilation; the fresh-source WGPU build remains the decisive verification. A lightweight `repo tools exec rustc` attempt was cancelled when it began promoting a full live-tree snapshot.
