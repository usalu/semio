# Stdio Recovery at 15:59 UTC

A replica batch restored stale implementations in the synchronous test-file router, remote native-source selector, Cargo workspace provider entry, and script dispatch entrypoint while leaving their async callers and tests in place. The previously tested targeted hunks were reapplied against the live preimages; unrelated contents were retained. No Cargo build was launched.

Focused live tests passed after recovery: `20261210T155901016Z-73640-6644cj` (two provider cases including the actual entity catalog), `20261210T155901042Z-73641-2ieumw` (exact Rust routing and missing-authority refusal), and `20261210T155901028Z-73639-m5a814` (remote native selection). These do not replace the registered Stdio execution.

The Rust discovery response shape remains present, including supportedVersions, resultType, ttlMs, cacheScope and `_meta` serverInfo; its handler still sets negotiated version and era, so this check does not establish stateless behavior or a compiled/reconnected result.

The restored production source SHA-256 values at 15:59:26 are `2459b79c3c001807668aff3640a29c647b028ab2bc53e6434ab8a91d66771ecd` (test-file router), `d44e0b9cdb32144df0c80c1b747c568ecbaad14ab5b0dd213052d644ead04703` (remote native-source selection), `6b751aa91c1c77464eedc88e013e4ef10323565d26eda947006cfbe78fefeca2` (Cargo workspace provider entry), and `bca8e3e855fd5237b3609445a32e8d40a7569977b2ec360e85d5a630c5d05f1f` (script dispatch entrypoint).
