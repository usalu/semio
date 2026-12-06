# Native package-script lookup

The Rust resolver now expands package roots in order and stops at the first usable script. It resolves the interpreter once an existing script needs it. Failed interpreter lookup still records every candidate. On this checkout six installed package scripts resolve under the first root. The former path scanned the ten-entry wildcard installation directory for each of them before checking the first candidate.

A language-neutral change-during-enumeration vector failed on the prior implementation. All five focused native tool tests passed after the change. The post-change CLI has digest `624db660b17d4e2815cfa260d5f0f729bca4f0e337f94f291f06f2cd178e7130` and passed all ten bilingual physical gate cases.

The public CLI returned byte-identical 36-row inventories on four isolated setups covering first-root success, wildcard fallback, missing packages and missing interpreter. It also matched on the live checkout. Across eight warm runs per executable, median latency was 31.07 ms before and 28.23 ms after. Their ranges overlapped. The measured comparison does not isolate the size of the improvement due to this change. [Public fixture and order oracle](verify-tools-list-lazy-roots.py) · [Live measurements](🗑️generated/routes/tools-list-lazy-live.json) · [Source roster](tool-root-materials.txt)
