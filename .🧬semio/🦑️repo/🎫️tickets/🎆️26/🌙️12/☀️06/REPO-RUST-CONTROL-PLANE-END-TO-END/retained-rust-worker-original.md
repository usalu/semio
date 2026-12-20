# Authenticated Retained Rust Worker Original

The dedicated worker entry accepts one bounded UTF-8 submission on standard input. The first-party fleet verifier authenticates the submit role over the exact named worker, nonce and time window, native platform, compiler generation, selector and sorted replica watermark. Worker setup verifies its own registered identity and result-signing key and waits for the replica to cover that watermark.

The worker confirms the physical managed generation path and issues a finite, offline native Owner Original through Process routing. The runner requires that exact live Original and its issued control. It then verifies the immutable checkout bytes and source selection under local admission and requires the signed platform and pinned compiler generation before compiling. The worker completion verifies the signed receipt and its exact request binding before returning it.

The nonce is spent before Original creation under a machine-local worker lease. Cleanup streams the private directory with an authored per-worker limit of 128 nonce markers and one abandoned staging file. The verified control directory does not consume a marker slot. Each marker read is bounded to 17 bytes. The existing durable file publisher orders the temporary file write, file sync, rename and supported directory sync. Cancellation or failure before publication permits a retry while the original signed time window remains open. After publication the same nonce is refused, including in another process. A retry requires a newly authorized signed request and nonce. The claim remains until the signed expiry, and a failed Original or missing receipt cannot release it early.

## Verification

The exact worker Original fixture passed three tests and 37 assertions. Eight request cases agreed with an independent SQLite oracle. The positive fixture used isolated fleet registrations, a synthetic ready record and cursor, and a real retained checkout holder. It issued a genuine Native Worker Original, refused copied invocation and control objects, rejected another workspace and a closed Original, and checked a signed fixture receipt. A separate fake child process reproduced replay refusal from the durable marker. The saturation fixture filled all 128 slots, refused a new claim, expired one and admitted a replacement without counting the permanent control directory. No compiler, live signer or fleet dispatch ran.

The selector, retained source, harness, pin and receipt fixtures passed another five tests and 270 assertions. The scoped whitespace check passed.

The fleet route remains closed. The next acceptance gate is to bind the named scheduler action and signed submission to a dedicated child of the admitted sealed worker implementation, then validate one actual local compiler and harness path against its captured source and registered receipt before admitting fleet traffic.
