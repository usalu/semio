# Typed member snapshot integrity implementation

The typed original record opener owns its snapshot until a new bounded verifier stage has accepted it. The default verifier accepts; the Draw member producer selects a verifier that checks all original asset hashes with the existing `AssetIntegrityCursor`, one bounded chunk per turn. The opener checks grant/fuel and request authority before verification; on refusal it retains snapshot and request for existing incremental retirement. The verifier is required to be allocation-free and without owned backing or a destructor.

Production paths (relative to repo root):

- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🫴️record/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/🦀️.rs` and its `🔣️.json` contract. Layout registers this producer in its existing owned host arena.

Tests added in the opener's `🫴️record/🧪️tests/🦀️.rs` cover a denied verification turn, rejection before handoff, and cancellation/retirement while waiting at the gate. The Draw producer `🏭️member/🧪️.rs` tests three bounded turns over 600 bytes, with a SHA-256 digest calculated independently by Python's `hashlib`, and a mismatched digest. Existing language-neutral asset-hash fixture and TypeScript validation oracle passed (`repo tools exec --light bun -- test './✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️tests.ts'`: 2 passed). This does not execute the Rust hook.

Managed focused Rust tests were submitted and are waiting on machine capacity; Rust compilation and their outcomes remain unverified. A rustfmt parse attempt also waited for capacity and was cancelled. No claim is made about mounted browser/desktop release reachability. Native release must include the above sources and verify the actual member route; run both new tests and existing original custody tests when capacity permits.
