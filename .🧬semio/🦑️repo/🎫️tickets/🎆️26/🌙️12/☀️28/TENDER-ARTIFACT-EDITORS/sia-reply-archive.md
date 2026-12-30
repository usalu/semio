# Swiss supplier reply archive

The `.bid.zip` format packages one original supplier response per VAT rate. The manifest is `semio-sia-replies.json`, with version 1, the bidder name and each part's VAT rate and original basename. The corresponding member path is `vat-<rate to two decimal places>/<original basename>`. Files with the same basename at different rates occupy separate directories. The writer emits members in numeric VAT-rate order and the reader returns parts in that order. The format preserves the source filenames, including case and Unicode, and all source bytes.

The reader checks the ZIP32 member inventory, local headers and CRC values through the tender archive utilities. The reader and writer enforce 32 MiB bounds and 1–64 unique VAT rates from 0 to 100 at two-decimal precision. The member names must be portable basenames with a CRBX, E1S or 01S extension. The manifest is limited to 64 KiB. Bidder names may contain up to 256 Unicode characters and must contain visible text. Each original basename may occupy up to 240 UTF-8 bytes.

Source format and issued-request validation occur in the bid comparison workflow. The archive fixture uses synthetic payloads to isolate byte preservation from those checks.

All three `sia-replies.test.ts` cases passed under Node. The tests use fflate to independently extract the written archive against the language-agnostic fixture and create a compatible archive for the reader. They also cover invalid manifests, unsafe names, unexpected and missing members, damaged payloads, and size and rate limits. Strict TypeScript compilation of `formats/sia-replies.ts` passed.
