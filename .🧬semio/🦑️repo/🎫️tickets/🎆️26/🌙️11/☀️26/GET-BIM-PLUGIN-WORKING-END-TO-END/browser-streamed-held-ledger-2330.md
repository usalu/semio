# Streamed held-checkout ledger verification

`withExistingCheckoutSnapshotV1` now passes its row ledger through the existing physical metadata reader and incremental SHA-256 rather than allocating a second full ledger Buffer. The iterator and its 64 KiB chunk bound, file size cap, no-follow physical open, single-link check, descriptor/path stability checks, exact byte count, cancellation and finally-close remain unchanged. The held 5f47 `.snapshot.rows` is 45,139,598 bytes; this avoids that allocation deterministically, but does not establish how much resident publisher memory was retained or saved. No source/artifact lease or token lifetime was changed.

The language-neutral 131073-byte fixture uses a Python hashlib SHA-256 oracle (`20261210T232932228Z-27982-mvfinn`). Before the source change the real existing-checkout test failed because it observed the full-ledger allocation (`20261210T232808041Z-23551-clpchi`). The final new test and existing scoped-custody suite passed 4 tests and 32 assertions in `20261210T233001350Z-29582-9njd15`; it tests digest, absence of the full allocation, changed bytes, hardlink refusal, pre-cancellation and actual body-entry counts. The new test also ran with no special output environment in `20261210T233005404Z-29858-3d4aqc`. A first combined test run exposed an EXDEV fixture hardlink mistake; it was corrected to create the link on the same volume. Its exact abandoned synthetic test generation was inspected and removed in `20261210T232945277Z-28789-dyc8vn`.

Independent actual-held-cut check `20261210T232947466Z-28876-1pm811` verified exact 5f47 digest, holder present inside and removed after, with no allocation of the 45,139,598-byte ledger size; independent hashlib `20261210T232908582Z-26759-9b4vnp` matched the ledger digest. This is a real source function check, not publisher RSS or a browser result. The old 29 publisher pins do not include the changed checkout-snapshot owner; any fresh publisher still needs its ordinary sealed source, exact guard, proof, capacity and disk checks.

Current SHA-256 values from `20261210T233012097Z-30165-gu1qdx`, relative to `🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot`:

- `🟦️.ts`: `9fdc046ab8d3963b49193dd02e711f04eba18c40136e292d398f62c6b35ccb6c`
- `🧪️tests/existing-ledger-hash.test.ts`: `0bda6a117a060e79e02e8401ef5877850a69d3a05b61173b599ac5a66039a6b5`
- `🧪️tests/existing-ledger-hash.json`: `97cdeac9647801f038228e82a9c9f99b4f4c160d868fb65aa1da80350f618101`

A first light test invocation auto-promoted unrelated repo entry implementation seal `6d4c4ab7804d` before refusing its test operand without `./`; the corrected runs above executed. No browser, Rust compiler or explicit publication was started.
