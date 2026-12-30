# Snapshot grant ingress repair

The live build caller imported two absent owners: `🏗️build/📸️snapshot/🪪️site-grant/🟦️.ts` and `🏗️build/📸️snapshot/🪪️flow-grant/🟦️.ts`, each with an absent schema. The same parent snapshot and Flow reference source had identical SHA-256 to g1-m20 before exclusive file creation. The exact peer source and schema bytes were restored without changing invocation guards.

- Site owner `ed23e39d3eb97be5ce9f139e503cab097970d38a493e95bd2e011888498129e9`; schema `25947d0cb9ac6b137ac73b427e9f4dc69e0687ab12286f860252f0a4a06f814c`.
- Flow owner `cdf343416d8374d5c5f3b51d87e3a07faa01e76ff3409e4a837c4c48542a33d3`; schema `a7d5ea445f4f3bb6900e07dc9474662634ccdd7831fd76e9c626a278fb88aa42`.

Caller import now succeeds (run `20261228T093335865Z-65861-1lol42`); the site selector accepts the named release and rejects the prototype and an extra positional argument (run `20261228T093401060Z-66935-n3ytne`). A preliminary probe expecting the selector itself to reject `--snapshot=evil` failed (run `20261228T093355163Z-66718-w29llm`): this selector accepts syntactically valid generic flags; no conclusion about downstream snapshot or grant authorization follows from that probe.
