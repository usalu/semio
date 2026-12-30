# Shell document archive input owners

The live React source linker followed the document backbone imports but found both archive pair and size owners missing. The previous frozen shell shows that the load path decoded recursive archives with no separate SPR field, cloned raw Pack/SPR pairs, and applied the canonical archive limit before starting asynchronous actor work.

The restored pair owner preserves those two input forms. It measures raw pairs before copying and retains each accepted raw field in a typed byte array. The size owner uses the canonical wire codec's encoded length, including framing, without materializing a second archive.

Two focused Bun cases passed. Protobuf.js independently produced the canonical framing for the neutral bytes. The cases also exercise mutation of the caller buffers after adoption, a truncated recursive archive and a declared oversize payload whose bytes cannot be read. The live Sourcing renderer link now covers 2,450 modules and reports zero problems.

The fixes landed after the native component source snapshot. A new Vite bundle and browser archive roundtrip are still pending.

[Neutral fixture](document-archive-pair-dec28.json) · [Test](document-archive-pair-dec28.test.ts)
