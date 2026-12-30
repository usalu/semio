# Portable invitation and review checks

## Working with an invitation

In **Share project**, choose **Export current revision**. The invitation backup is a .tender.zip containing the bill and a manifest. This action omits original files and project attachments. To add files explicitly, choose **Project files and ZIP** and check the selected material for sensitive information before distributing it. Estimates still use Tendering JSON for revision exchange.

After a supplier starts pricing, even a return where every price is zero appears as a pricing change. Compare the returned file against the exact saved revision that was sent. The comparison lists the change of purpose once, without an extra line for each unchanged zero. Removing actual amounts shows the former values. If an invitation would absorb another editor's newly entered price, VAT or commercial terms, the review reports a conflict and leaves the working copy intact.

## Verification

- [Portable archive checks](invitation-archive.md) cover file-free invitations, selected supplements, original files, integrity checks and malformed markers. The checksum binds invitation status to the current document. It does not authenticate the sender.
- [Peer protocol checks](invitation-peer.md) cover serialized proposals and receipts. Both devices need the same protocol version. Version 2 requires an explicit pricing flag on every proposal.
- [Peer browser check](verify-invitation-sharing.mjs) pairs separate English and German Chrome profiles. It covers conflicting quantity edits, saving the incoming invitation independently, declining, starting pricing with all-zero prices, adopting the result with local changes, and reloading.
- [Offline mobile Chrome](verify-invitation-archive.mjs) verifies an Excel invitation stored in a project ZIP with its exact original. The receiving project starts pricing and returns an all-zero file. A comparison against the shared revision applies the status while retaining a different local quantity. Reloading confirms both.
- [Firefox and system WebKit](verify-invitation-engines.mjs) opened an invitation workbook, exported a file-free ZIP, started pricing, imported the saved ZIP and checked that PDF defaults returned to unpriced. The harness intercepted the download Blob in both engines. Chrome exercised actual browser downloads.
- The language-neutral invitation review cases cover both directions of a status change, independent edits, unchanged documents and the distinction between absent prices and zero. The test suite also checks rejection when combining an invitation with pricing would be inconsistent.

## Scope

[Standalone Tendering JSON and CSV](invitation-standalone.md) now preserve invitation intent. Extracting current.tendering preserves the marker but omits originals and attachments. Use the complete ZIP when those are needed. Verifying ZIP integrity does not check free-text content or attachments for confidential material. Native desktop editors and pairing over external networks were outside these browser checks.
