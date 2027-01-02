# Worker paint receipt stage

The staged worker posts `browser-actor-mount-paint` only when the exact captured mount remains current and the exact patch offer receives an acknowledged verdict. The payload retains the offer owner and original receipt bytes, alongside the mount, surface and revision. The response decoder validates the typed mount and reuses the canonical UI patch result parser for receipt and owner fields, additionally requiring a mounted matching surface and a positive revision.

The review at `🗑️generated/bim-worker-paint-receipt-stage/review.json` has SHA-256 `489bc636bc7a0935a087c033cf1b58aee5dcd80603c0912d700bf156a3644204`. All five before hashes match the corresponding after hashes in `schedule-outline-disabled-mount-custody`. The staging script is `bim-stage-worker-paint-receipt.ts`.

`bim-worker-paint-receipt.test.ts` passed three tests with 28 assertions. These exercise the staged paint function, real canonical receipt parser with malformed inputs, and a SQLite mount/surface identity oracle. This stage does not include Shell receipt handling or renderer lookup.
