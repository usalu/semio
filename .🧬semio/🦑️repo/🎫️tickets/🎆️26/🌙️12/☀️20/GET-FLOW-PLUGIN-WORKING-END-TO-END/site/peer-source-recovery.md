# Authored source recovery

The fleet mesh reported the exact missing source on other authorized replicas while this machine lacked it. The bounded read supplied a path, byte count and SHA-256. I independently verified those receipts and installed only absent files using an exclusive atomic link. Existing local files were preserved even when their bytes differed. No source was copied into tracked ticket files.

| Owner | Source evidence | Result |
| --- | --- | --- |
| World3d mesh body decoder | m08, m10 and m20 agreed on 5,232 bytes, d725fe6a88c4 | Restored in 20261227T043646677Z-6353-se6qra |
| Rust image metadata | m08 supplied the newest inspected source, 26,303 bytes, 9e2423167856; m10 and m20 had an older 22,809-byte revision | Restored the newer source in the same run |
| TypeScript image metadata and orientation | Peer receipts agreed on a58e2652976b and aa77352a9bbb | Restored in 20261227T043819527Z-9835-xayuy2 |
| Dev preflight gate | m08, m10 and m20 agreed on e60b44dad7c5 | The matching file arrived locally while the batch was prepared, and was preserved |
| PluginRuntime commit order | m20 and the server agreed on bb40803dd23f | Restored by the renderer lane |

The existing local World3d scene schema differs from the peer revision. Its authored mesh fields are being compared without replacing local source. The Surface retry cleared the original missing module check and exposed a duplicate identical history-limit declaration in the replication Cargo manifest. Removed only the duplicate (20261227T043908226Z-12133-tncleo). Bun and the independently managed Python TOML parser verified the retained feature forwarding (20261227T043918325Z-12591-xpst5m).

The original Tree sweep and store-read notice were also found on matching peers. The Tree owner was reconciled to its authored contiguous-range contract and retested. The World3d scene schema was merged by mesh-related hunks only, with the current instance and environment code preserved. The restored decoder and independent Three.js bounds passed 23 assertions (20261227T044345917Z-24164-ac3zqu).

## Descriptor graph input

The eleven-owner release descriptor plan ended with code 75 in run `20261227T043221766Z-95026-hlixne` because its snapshot was missing the Nx received-pool check. Fleet worktree reads from g1-m08, g1-m20 and g1-server agreed on the 713-byte `received-pool.ts` payload with SHA-256 `d4e4b7f581b0f249a153b51c242b398bd9b4ece5df8ac0b2d87431d1e4fcb378`. Verified and installed the exact bytes with an exclusive link in run `20261227T044938809Z-39320-nm3tyu`. The same snapshot predates this repair.
