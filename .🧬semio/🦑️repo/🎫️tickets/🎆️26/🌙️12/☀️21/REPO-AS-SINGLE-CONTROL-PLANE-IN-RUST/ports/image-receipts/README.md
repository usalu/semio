# Image receipts (step 1)

`sh apply.sh` checks, `--apply` writes.

| Point | Verdict | Change |
|---|---|---|
| (a) `writePersistentReceipt` has no recheck after the writes | Protects: a stage receipt rewritten during the flush was acknowledged as a ready image that every later retirement refuses (stays mounted and charged). | Recheck after the directory flush. |
| (b) removal checks between the unlinks | Protects: a refusal after `image.json` is gone leaves a directory no retirement path accepts. | All receipt checks sit before the first unlink (`removeSettledNativeImageV1`, `retirePersistentNativeFundedChildV1`). Claim checks stay between the unlinks. |
| (c) lease database lockable after a failed borrower close | **Not a fault.** My sandbox resolved the package import to the live tree, so two instances of the descriptor module existed. With one instance the lease stays held. | None. |
| found in the same law | The fresh underlying mount directory was not checked to be empty before staging and mounting. | `requireEmptyNativeImageMountDirectoryV1` in the creator. |

- New law `🧪️tests/receipt-interleaving` (real files, the writes injected through the ports, `bun:sqlite` compares): 5/5,
  0/5 on the old code.
- Corpus `fundedStaging`: renamed reader, four unlinks' current names; `Number.isSafeInteger` dropped (the receipt schema
  already bounds the value). `stages the original funded sibling` passes.
- `funded-creator` port list gained the new call.

**For the second reading (sync-ready):** (b) removes the per-file recheck between the unlinks, so a receipt rewritten in
that window is now removed with the rest. The directory is held by the exclusive writer, and check-then-unlink had the
same window.
