# SQLite guest input slot: canceled-body retirement failure

## Symptom

`probe_sqlite_original_guest_input_slot_canceled_body_retains_receiving_owner` panicked in the close loop with
`OwnershipLimit: encoder retirement exceeds original physical grant`, with zero progress.

## Diagnosis

Production code is right. The refusal comes from `NativeEncodeControl::close_retirement_recipient_into`, which checks the
next step's `RetirementDemand` against the grant of that funded turn (`retained_clone_grant_admits`).

I printed the quoted demand and the remaining grant before each turn. The close walks the retained snapshot owner in 12 steps.
Some steps copy about 26 KB and birth about 13 KB (copy 48, 26048, 40, 26080, then 25856 twice and more).
The loop subtracts each step's progress from the fixture's `closeGrant`, a cumulative budget of 65536 copy, capacity and release bytes.
After 11 steps the copy budget left was 12893 bytes while the next step demanded 25856. The close is correct; the budget is too small
for the cumulative copy needed to retire the canceled body, which is larger than the original (earlier) retirement path used.

## Fix

Test funding only: `closeGrant` in `🧪️tests/🧫️fixtures/guest-input-slot.json` raised from 65536 to 262144 bytes (copy, capacity, release).
That is above the roughly 100 KB total requirement. It still differs from the caller `grant` (1048576), which the TS schema
test asserts, and `deniedCloseGrant` is unchanged. The test body is untouched, so the harness pattern
(`driven`/`bank_run` funded turns, independent caller wallet) is kept.
