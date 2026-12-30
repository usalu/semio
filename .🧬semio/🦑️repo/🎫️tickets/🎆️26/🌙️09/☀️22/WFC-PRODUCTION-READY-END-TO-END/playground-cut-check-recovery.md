# Playground session cut-check recovery

Descriptor run `20261227T005446737Z-53370-xrd26y` reported the missing `👓️reading/📸️cut-check.ts`. It was absent locally and restored exclusively from g1-m11 peer bytes, SHA-256 `9f34e5863edf4cfb794dc2a31167864c5fa737983e072e94a0ea33d7bf4092ac`. The live reader imports and calls the exact exported function.

Focused checks verified acceptance of a stable expected cut, refusal before session read for wrong expected identity, refusal after read for changes in each of five identity fields, and withdrawal before session read. Runs `20261227T010717797Z-81164-11hyv9` and `20261227T010724366Z-81494-4cl48n`. No full build or source snapshot modification was performed.
