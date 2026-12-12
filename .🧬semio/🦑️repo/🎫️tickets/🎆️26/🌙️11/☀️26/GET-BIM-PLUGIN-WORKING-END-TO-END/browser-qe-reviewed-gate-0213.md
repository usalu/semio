# qe reviewed browser producer gate

The reviewed-stage table now also pins qe descriptor `4b1f0ff4b8734040c5c2cc0d845e6fcd412f11c24d187421f37b1420b8dbed89` and patch `45bc00ab48abcc42cc86bb751e504d464a06c685657f448b9c526a47763e5df7`. qe and qb have the same 28 path classifications, both exact House inputs and both external geometry pins; qe differs in three staged postimages. The pre-spawn gate still requires an owned workspace-origin checkout holding those postimages and external geometry bytes; the post-build gate additionally requires the 18 stage runtime files and geometry producer as unique matching WASI compiler inputs. Prior pw, q0 and qb contracts remain.

Exact descriptor/patch comparison `20261211T021312560Z-68477-k996io`; the test first failed for the missing contract in `20261211T021322852Z-68607-8jvy56`. Focused stage and successor suite passed five tests with 62 expectations in `20261211T021351585Z-69006-00kted`, including equality of the qb/qe classifications and geometry pins. The real held historical 5f47 cut refused before a producer callback in `20261211T021351597Z-69007-2kkeb0`. No qe-positive source snapshot, compiler artifact, publisher or browser execution has been observed.

## SHA-256

- `bim-stage-binding.mjs`: `575cdcfa8fcd6efeebb927f5bd1e58b081eb253da6c84cd728795e9136d53bdf`
- `bim-stage-binding.test.mjs`: `f4667c2672ea6eb2fb999dfad34b761f8c4e2c2702591297fbd7f3a89e10cf55`
