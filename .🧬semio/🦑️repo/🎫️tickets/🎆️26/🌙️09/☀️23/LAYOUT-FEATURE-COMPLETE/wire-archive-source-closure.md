# Wire archive source closure

The live wire-contract entry imported a missing archive extraction. The retained `82d26b011b28` source supplied the archive types, byte and member limits, and the complete channel and persisted archive codecs, including the exact length estimator. The archive source was restored through exclusive creation in run `20261227T051435446Z-26824-mrpspv`. Its binary helper, replication limit, and schema imports use the same source authorities as the earlier inline implementation. Callers keep using the existing wire-contract entry.

`wire-archive-closure.test.ts` runs the live entry against the original language-neutral Rust decode fixture. It checks matching raw channel and persisted bytes, reported length, decoded ownership, zero-copy byte views, and refusal of all four malformed rows. Both focused tests passed in run `20261227T051509371Z-29696-2h0229`.

