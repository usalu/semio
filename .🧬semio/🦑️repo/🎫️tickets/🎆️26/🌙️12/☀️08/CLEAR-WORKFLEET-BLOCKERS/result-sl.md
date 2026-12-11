# Lane SL: startup law fleet-entry

## Done
- Cause: the fleet entry closure (78 modules counting the driver) reached the host-capacity sampling group (sampling, decision, decision/observation, profile, native-footprint, native-memory, 6 modules) only through one static import in `🏗️build/💥️broken/🛰️shard/🟦️.ts` (`hostAvailableOrFreeBytesV1`, used by `brokenSelfV1` alone). The fleet readers import the sweep/shard modules for the broken board. Not replica/supervisor/resilience: none of those modules are in this closure. (Both sealed `.cache/f/code` copies of the shard file are identical to the live one and from the afternoon, so no older closure was comparable; the diff was done by import graph.)
- Fix: the shard module now loads the sampling module lazily at its single use site (`createRequire(import.meta.url)(...)`, the same lazy pattern the caller uses for the cargo contract). Behaviour identical (same function, same result, loaded on the first `brokenSelfV1` call). Budget untouched.
- Closure now 71 modules (limit 72, was 78).

## Verified-by
- `bun test` of `🚦️startup/🟦️.ts` from the repo root: 5 pass, 0 fail (run from a subdirectory the bundler-closure test fails on a MODULE.bazel root lookup; always run from the root).
- `💥️broken/🧪️tests/🟦️.ts`, `🏥️compile-health/🧪️tests/🟦️.ts`: pass. `💥️broken/🧪️tests/🔁️continuous/🟦️.ts`: 2 fail, both "oracle: cargo itself" cases that shell out to raw cargo (status/parse of a scratch cargo project); they do not touch the shard module and are cargo-environment failures.

## Not done
- Replica/supervisor/resilience suites not run: no file of theirs changed and none is in this closure. No INSTALL REQUEST needed (TS source only).
- Margin is one module; the next import into the fleet closure will trip it again.
