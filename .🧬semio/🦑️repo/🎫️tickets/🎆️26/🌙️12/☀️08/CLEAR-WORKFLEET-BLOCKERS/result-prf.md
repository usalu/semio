# PRF: profile module test imported names the product does not export (13 Dec 2026)

## Done
- Verdict: test drift, not unimplemented test-first work. The product (🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔬️profile/🟦️.ts) is schema-first (`PROFILE_POLICY_V1`, `parseProfileRequestV1`, `profileOnceV1`, `captureCpuProfileV1`, `watchProfileRequestV1`; schema `Profile`, `ProfileRequest`, `ProfileResult`). `captureProfileV1` and `processProfileRequestV1` are the old names of `captureCpuProfileV1` and `profileOnceV1`. The old test also relied on a closed ticket folder and a random invalid id; the schema says `ProfileResult.id` is any string and the product answers `invalid`.
- Retargeted 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🔬️profile/🧪️tests/🟦️.test.ts to the current API, now in the OS temp dir. It keeps what the sibling `🟦️.ts` does not cover: racing answerers capture once, out-of-bounds and aborted requests fail bilingually, inspector stops on abort, watcher takes nothing after abort. No product code changed.

## Verified by
`repo test-file`: profile/🧪️tests/🟦️.test.ts 4/0, profile/🧪️tests/🟦️.ts 5/0, replica/🧪️tests/🔬️profile.ts 3/0. `repo typecheck` of the profile module: 0 errors.

## Not done
Nothing; no cargo run.
