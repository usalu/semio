# Compiler wrappers hung on the held fleet store (2026-12-22)

## Observed
- Launch `dec22b` stood still in the surface stage for about 19 minutes: four rustc wrappers at 0 % CPU, blocked in `openat`.
- The store gate verdict for `/Volumes/semio-store` was `waiting-for-consent`. Calling `cacheRefusalStampV1` alone reproduced the hang in the same call.
- Inferred, not seen: a macOS network-volume consent prompt for the app is unanswered. Answering it is the user's decision.

## Cause
`remote-cache/fleet/refusal` read `retired.json` and the published registration from the store synchronously before each credentialed cache request, without `storeGateV1`.

## Change
- `refusal`: both reads ask the gate. Unread parts of the stamp are `?` and never count as a changed credential (`cacheRefusalStampSameV1`).
- `identity`: `syncFleetIdentityV1` settles the gate first and returns its reason.
- `fleet`: the server key is read only from an open store; a refused answer settles the gate before it is classified.
- Store gate law fixture: two exemptions removed, their files are gated now.

## Checks
- On the held volume: hung before, returns in 0-1 ms afterwards and the process exits in 0.03 s (3 runs).
- Fleet suite 25 pass (one new held-store test).
- Identity suite 9 pass, 1 fail: the OpenSSL cross-check cannot load the key with this Mac's LibreSSL 3.3.6. No run from before the change exists.
- Law suite 1 pass, 1 fail: the failing test lists ungated files that were not changed here.

## Workaround in use
Launch `dec22c` runs with `SEMIO_OFFLOAD=never`, because the store cannot be read. It therefore does not test offloading with a held store.
