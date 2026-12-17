# Source-bound PackBytes quote

Flat isolated candidates and base SHA-256 hashes are in `🗑️generated/pack-octet-quote/inputs.json`; they build on the earlier source/packet quote stage. No live or pi source was modified.

The raw packet now quotes PackBytes field selection, native ClipboardOctetReader admission, and bounded byte-array validation. Each raw quote includes the phase receipt plus one field projection and one reader action; the parent ActionPacket adds its own source-bound fragment projection. The original source and issuer checks continue to run on the actual field and byte reader. Validation uses the reader's existing demand, Work and exact unsigned scalar rule, without flattening or replaying the source. It chooses up to 128 values from the admitted Work, including the empty-array sealing step.

The selected raw child is reborrowed with exactly its quoted Work after fragment selection. This is necessary because projection can consume less Work than its advertised upper bound; granting the surplus would otherwise silently enlarge an adaptive byte window after its quote. Insufficient Work returns pending before the raw action; no new allocation is performed. Existing posted field receipt and errors remain in the original result path. The next JSON driver birth, scan and header phases remain explicitly opaque.

A small Rust law compiles the actual extracted window function and checked 156,861 length/Work combinations, plus maximum Work, including exact reloan stability and clipping. This is not a native effect or integration compile. The paid V1 producer candidate must be recomposed with these exact files before a managed typecheck.
