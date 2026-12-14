# Prepared Pin Verification

The extracted verifier fixture checks held proof, selected pin, source and Cargo freshness inputs, artifact recheck, and final proof custody. The foreign-origin case models the actual retained-index reader boundary, which rejects a workspace that is neither the current checkout nor its snapshot. The mocked case uses a plainly foreign workspace and does not exercise snapshot recognition.

The missing-toolchain fixture case is skipped: the Cargo freshness helper requires a recorded manifest and lock, but no explicit toolchain-entry requirement was established. This test does not prove that a missing toolchain is rejected. The valid case uses test ports; it does not exercise a real retained compiler packet.

Focused Bun run: 8 passed, 1 skipped, 43 assertions.
