# Nested Preserved Files

Four directories in `.cache/f/lost` contain one file each under its original relative path rather than `.lost.json` metadata. The local conflict ledger contained no matching digest, so these observed hashes establish only a baseline for future integrity checks, not independent proof of their original contents:

| Directory | SHA-256 |
| --- | --- |
| `1797620000834-000000-g1-m03` | `b1f56c0eadfef8c8e875674e6dfe6c00011639f226bba6d06f6f89baeaca957b` |
| `1797629521279-000000-g1-server` | `f96e8d101665d295b22606c939ffaec060b9060cae609d8489939e077ca7fa94` |
| `1797619973334-000000-g1-m03` | `fba45fe5cec560256ffc372d697203b88e74fdacb3559d1913b5551fb8f07331` |
| `1797626913757-000000-g1-server` | `369153659c95e6cf39e91b9e779b367954a47cc9f507c7943d780c10b9c20f6d` |

The preserved files were left in place.
