# Native Inference Custody

The workspace now initializes its existing retained guest inference store and exposes its typed owner. Guest completion captures the admitted artifact pair, service declaration and hub subject; both synchronous and submitted runs publish only when the job registry accepts success. Reads rebind the current pair and require exact custody before returning the retained value. The former process-global result cache was removed.

The untrusted-content schema hashes content incrementally and checks cancellation between bounded chunks; the digest remains the SHA-256 of concatenated parts.

Changed files under `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`:

- `🧬️schema/🛡️untrusted-content-schemas/🦀️.rs`
- `🏠️workspace/💡️inference-facade/🦀️.rs`
- `🏠️workspace/🛂️gateway-backend/🏗️open-and-discovery/🦀️.rs`
- `💡️inference/🏃️run-handler/📥️result.rs`
- `💡️inference/🏃️run-handler/🦀️.rs`
- `💡️inference/✅️request-validation/🦀️.rs`
- `💡️inference/📤️submit-and-guest-jobs/🦀️.rs`
- `💡️inference/🛠️tools-and-resources/🦀️.rs`
- `💡️inference/💼️jobs/🦀️.rs`

Added a standard SHA-256 vector and cancellation checkpoints in the schema unit test. The existing retained-result fixture tests cover owner isolation, exact declaration and pair matching, publication winner, and concurrent readers. The configured native compile is running under the parent task; these tests have not yet been executed in this subtask. No dependency or lockfile change is required.
