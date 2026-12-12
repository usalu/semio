# Relayout refusal diagnostics

Run `20261210T193012294Z-59350-ugomq5` completed with five typed shard-selection refusals and zero moved bytes. The old receipt discarded `ensureNativeImageShardV1`’s reason. Exceptions instead propagate and do not produce this completed receipt.

Read-only selector replay `20261210T193310930Z-60621-z9lxvk` used the current actual policy, ledger and `statfs`: zero live shards, 31,573,348,352 host-free bytes, 245,107,195,904 volume bytes. All five exact paths returned `host-free`. This is a current replay, not proof of the unrecorded historical decisions. The policy reserves ten percent of this volume before allocating at least eight GiB of shard headroom.

The owner now includes the existing bounded selector reason on refused attach and migrate steps while retaining status and source restoration. It exposes no error messages or paths. Actual thrown exceptions retain their prior propagation semantics. `🔣️relayout.json` defines the refused-step schema and the neutral fixture covers all six reason values; SQLite independently checks the fixture. The real fake-lifecycle case checks all six refused migrations and source preservation.

Focused red run `20261210T193349270Z-60900-79w1ac` failed on the missing reason; full focused image suite `20261210T193404530Z-61072-ux6y28` passed 9 tests and 508 assertions. No live maintenance ran.

Source SHA-256: `83464565ba03b99191e30db90f08c5f66229ed4a297d721f20b928689b3e000d`; schema: `f25f7ef229694c60d039c383024b04d888a854c5666b53fa358a9617c48cd4ed`; fixture: `aa05373b227239002e23a13e84ab034347de66403d44ca7e2ca54c2d887761f4`; test: `28d2a19ac22c01911410dcaa2d6b718f8b0cfa27b0a7b9b8da34ef0cdee32a9b`.
