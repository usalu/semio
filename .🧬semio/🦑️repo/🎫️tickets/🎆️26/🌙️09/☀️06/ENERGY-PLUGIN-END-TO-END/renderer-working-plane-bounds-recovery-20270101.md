# Renderer working-plane bounds source recovery

The real renderer entry was blocked because the mounted working-plane surface asks the sliced index for its retained broad-phase root and the ray cutoff test. Both were absent locally. The published g1-m16 patch announces HLC `1798801117161`, original blob `b0c13dd84284365dad3e9f19ce1a717dc4d9760e9e11fff62f52c079015756bb`. The original module supplied bounded accumulation, share publication, revision retirement and the existing slab routine at the public boundary. The local affine transform had meanwhile added matrix length, finite value and finite result validation. Recovery in `20270101T123611296Z-56166-75ja6c` combined the exact published broad-phase source with the whole current affine section. The reconciled SHA-256 is `cfd304877f66dc20c7d7d5b1c2c126dfdd9a787d56d3c222479feff7ee17504b`.

Independent Three.js agreed with the live broad phase across 25 ray and cutoff comparisons. The full index still identified the expected first triangle, the previous revision released its root and cancellation published no replacement root. Run `20270101T123651618Z-57002-2zu0l8`. The actual renderer entry advanced to the separately missing cooperative ZIP writer in `20270101T123628438Z-56552-v5x2j5`.

[Independent affine law](surface-raycast-affine-boundary-20270101.md) · [Replica inventory](renderer-descriptor-liveness-custody-1232.md)

Both existing Vitest surface-index suites passed all 10 cases in `20270101T123827005Z-58852-l1ovyh`. The renderer entry passed after the verified encoder pair was restored. [Encoder source recovery](renderer-zip-source-recovery-20270101.md)
