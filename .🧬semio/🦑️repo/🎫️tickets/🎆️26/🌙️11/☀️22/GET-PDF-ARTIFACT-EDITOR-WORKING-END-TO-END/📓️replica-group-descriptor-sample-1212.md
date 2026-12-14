# Replica Group Descriptor Sample

At approximately 21:18 UTC, a bounded read of the shared store found `g1-m12` still retired by `g1-server`. Its published head remains segment 100, byte 275424, HLC `1796938014841-000033-g1-m12`, unchanged from the prior audit. Its latest attestation is stale: wallMs `1797091538456`, incoming 522919, and server cursor segment 529. It does not establish current convergence. The server head was segment 1464, byte 553264, HLC `1797110329647-000000-g1-server`; its contemporaneous attestation reported sync true and incoming 4. The official status query did not answer within approximately 15 seconds and the read request was cancelled. No daemon, retirement or journal was changed.

A read-only scan of the coordinator's last five segments, 1460–1464, approximately 5.54 MB, found no events for the following exact paths. Local SHA-256 values were sampled separately:

| Path | Local SHA-256 |
| --- | --- |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️merge/🟦️.ts` | `cc8931c8b0ccab192ecb9226cdc1698c7a5bb3b527b5c1009b4d975e57d44e5e` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️merge/🧩️core/🟦️.ts` | `804e8b527009870e3a7ef804ee46c17c5f722dad6ef435b5b389ee8087b8a82c` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🧬️descriptor-pair/🟦️.ts` | `2ac8851993db5e1c367bb97260fb7637b104c56f9e4a0a0e7223b4b6ba2ff271` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧩️members/📤️publication/🟦️.ts` | `444a3881e5303e7f00551d80b9d0eb2feaf3c4776390810e0e1a4047f5ba3315` |
| `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🏗️loader/🏭️factory-assets/🦀️.rs` | `10fc3da6897a98b33b2822cbaa7d4e45a71ab5b9aa818cc3e17cd2fbca4204c2` |

This sample rules out matching events only in the inspected server segments. It does not read snapshot entries or other origins, prove a current folded value, or establish safe re-admission. Runs `20261212T211919087Z-59403-e05t2q` and `20261212T211959519Z-60442-hlpe77` recorded the bounded samples.
