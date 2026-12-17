# Base lock and facade coordinator inventory

The captured cut has 19 stable origin heads and seven post-snapshot segments; g1-server segment 1464, byte 16797, HLC `1797070241425-000000-g1-server`. No fold or blob read errors occurred. Local hashes were rechecked after the fold: unchanged.

Eight local and eight peer locks contain the exact base package, and all eight paths are common and differ. The base facade differs too. All peer blobs were verified by recorded SHA-256 and length; only differing unique bytes were archived, then reopened and rehashed.

| Path | Local SHA-256 | Peer SHA-256 |
| --- | --- | --- |
| `✏️s/🔌️plugins/🌿️vcs/🗿️artifacts/🌿️vcs/Cargo.lock` | `165d1b457911c06519a15271689b4e3611fadca1f49deec8b6b36179ccc40b4b` | `d930c8e6610219952af349c38dae71c636b1e669d1c3899dbca3b5b4f87eb167` |
| `✏️s/🔌️plugins/🎪️demonstrator/🏭️bridge/Cargo.lock` | `1fdbf0ceb401d2382fd358bdc65d602af7fb5f4e1310f9d6785be0827ea58bf5` | `ee3d2902cb5cd9754486e501febda6c449d93aa36f7db6dd3bb6e4f3ae4e8066` |
| `✏️s/🔌️plugins/🎪️demonstrator/🗿️artifacts/🎪️playground/Cargo.lock` | `21c9aaeb5f4e148652de30b0b62532f76908405f48003e87c04669fd2d60ea2d` | `215b9660b5ec81e57851c13636542342d551a399d1c670a3959c45212fe5cab3` |
| `✏️s/🔌️plugins/🏛️architect/🏭️bridge/Cargo.lock` | `dcf99d30d2635d2fecd8d8596a9ce59a220811ffc35d52d59f2d678e74840196` | `5cada651a119caa80b78207d6eab7eff733b05ea54393efd9ebc0b7262304fda` |
| `✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/Cargo.lock` | `9565c03c1ad4418ea0db24e2e0d6bd60a6f108734e3d6d20e12bc4cce179fe69` | `3f3b62d111054be7e59e1a2b0f4a4bab72a9c75354b36db74ab2806056029d83` |
| `✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/Cargo.lock` | `ab02150f68368e7b629d87ec40cfd67ae3505a966993c622f6186aaa1c49ec6d` | `de49db6080b28fea2df81fb67769822e5371a91b6aa39b4346d2720457f0eab3` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.lock` | `23fee2267e3d2cfdf9fc6828403e8f57b0f98a64648edd402a2d910f29babd3b` | `98032d164e3756646001f9b9831403e4a837dd863ae7cb0aeae998631bf6ecdc` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/📦️packages/🦀️rust/🦀️.rs` | `fb7e72532c847c99b85c839ee0df98e56490d94d3829df8876832f8166744ebf` | `a919b13b2a1bd19bb0cf66890e18b33c4f3fdd52a708ee0f4702b7830b7a5654` |
| `🌎️hub/Cargo.lock` | `ed55ed3aa7ffea7afd77db27cde514174dd41fed2fb8d7a91e604bbe7963aeba` | `0b003d34a7d996abc58dfa365af8bb6dd3bae6d9e51c75053cda0e87aee82892` |

Flat content-addressed archive `🗑️generated/base-lock-peer.tar.gz`: 319,859 bytes, nine unique blobs, SHA-256 `466d20736c28240ea667d804ba4a25ff9fa2b8ae8d8bcd3dbc71d85ba1f56791`. Exact head records and peer lengths/HLCs are in `🗑️generated/base-lock-peer.json`. The coordinator can advance after the captured heads. No source or Store was modified.
