# R56 graph publication and build admission

R56 `20261228T093538724Z-78175-eoseu7` completed and published its selected graph from the verified `a9b4f78d650aa7735fbe0377f203bacf7a1b4b6a10f72dca2cb90ea9ed8a1cf4` source capture. It finished all 1,292 owner checks and expanded the graph to 6,230 indexed task entries. The slice log `001798456184898-16903.log` records a quiet seal, 3,448 ms for serialization and 13,122 ms for publication. The parent recorded `graph: plan answered and verified` and selected 29 tasks requiring execution.

This cleared the post-seal publication boundary that stopped R48. The active R56 parent now holds 640 MB and is queued to grow its execution reservation to 6,431 MB. The separate native tests have not started their compiler. No release WASM, packed site, acceptance run or Pages installation exists yet.


## Execution memory adjustment

The active runner automatically narrowed the reported execution reservation to 3,723 MB. Its broker request allows a reduced-start admission at 2,304 MB under the current memory and queue rules. The read-only [execution grant audit](r56-execution-grant-audit.md) confirms the run already permits one job and supplies no evidence that restarting with explicit one-job parallelism would lower that threshold. The verified plan remains active.
