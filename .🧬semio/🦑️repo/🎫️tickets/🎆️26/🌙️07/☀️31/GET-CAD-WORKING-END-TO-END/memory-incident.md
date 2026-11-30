# 🧯 Out of Application Memory on 2026-11-29

## What happened (from the system's records)
- macOS opened its out-of-application-memory panel at 15:21 (first loginwindow LowMemoryPanel event). The panel keeps sampling every 2 s while it is open: the events still arrive at 18:26 with 62 % memory free and pressure normal, so their duration does not show how long memory was short. The shortages themselves are the warden alarms below. When exactly macOS paused Claude Code is not recorded here.
- 15:1x/15:2x: available memory 350 and 160 MB, kernel pressure critical (warden alarms). Swap grew to 8 GB (15:31). Again critical at 16:3x, 16:5x and 18:0x.

## Direct cause: work started around the admission
- All native builds of this ticket ran plain cargo with the rustc wrapper removed. `repo capacity run` (admission against really free memory) was never in front of them. Several ran at once: workspace tests (-j 6, test linking), the hub wasm (-j 4), cad_geometry, vitest, typecheck and Chromium; at 18:08 five cargos, two tsc runs (one measured at 3,635 MB charged), one browser (1,737 MB) and one vitest worker (2,503 MB) within six minutes.
- The coordinator added lanes and allowed a third target directory, saw memory percentages (which hide compressed and swapped memory) and did not notice the panel; the warden's SIGTERM of rustc at 15:16 was read as an unknown kill.

## Why the repo tools did not stop it
1. No admission for foreign runs: a plain cargo, tsc, vitest or browser is only a warden subject, never refused at start.
2. The warden counts up to 50 % of physical memory of swap as headroom: it reported 9,900 MB headroom with 160 to 1,700 MB available and pressure critical.
3. Wrong victims: 303 suspensions of slice workers of mostly 0 MB; small just-started rustc were cancelled; the big consumers (test linkers, reported by an agent at about 5 GB each, not measured) kept running.
4. Suspending frees nothing: stopped processes keep their compressed memory; the granted graph process was suspended seven times at 3.6 to 6.4 GB and resumed.
5. The repo restarts slice workers into critical pressure about once per second.
6. The resident graph-plan worker alone is charged 4,916 to 5,244 MB (reservation 5,905 MB) on a 16 GB host while idle.
7. Units over the 1,536 MB library ceiling are only reported: semio_hub_cad 1,581, stdio_binary_mutations 1,572, plugin_actor_input_decoder 1,552, plugin_actor_input_wire 1,537, stdio_txt_tests 1,573, os_flow_host_core 1,581 MB.

## Done now
- Everything of this ticket stopped; `admit.sh` is the only entry (one heavy command at a time, `repo capacity run` reservation, at most 3 jobs, ended over 1.5x grant, under 2 GB available or at critical pressure). Tested: small runs, over-grant is ended (exit 137), hold refuses (75).
- `unadmitted-guard.sh` ends builds of this ticket that bypass it.

## Open (assigned)
Warden policy, start-time admission for plain runs, graph worker memory, carving, proof under load.

## Addendum 19:10: unbounded compiler threads
`.cargo/config.toml` authors `-Z threads=0` (every core per rustc); only the admitted path bounds it. `rust-native.sh` did not pass the plain-cargo bound, so t10 to t14 and the narrow runs compiled with up to 10 threads per rustc at -j 6. The repo's note (plain-cargo config) measures semio-s-artifact-stdio-binary-mutations at 600 MB admitted and 1,545 to 1,637 MB plain. Fixed for this ticket by `rustc-bound` (one thread); the unsafe default is with the watchdog agent.

## Progress 19:28
- Graph-plan reservation shrank from 5,905 to 1,676 MB (observed 959): the shrink works on the live host.
- A light slot (at most 1,536 MB) exists beside the heavy one; the repo queue still decides: a 256 MB run waited because the heavy run reserved 5,120 MB while using 1,958 (floor 2,048). Heavy reservation lowered to 3,584 MB (ended above 5,376).

## Proof under load, 20:00 to 20:06
- Run 1 (5 GB, fake rustc through python) and run 2 (12 GB): not ended, invalid: macOS python re-executes under its own name.
- Run 3 (12 GB, a C binary named rustc without any repo path): not ended; it held 12,288 MB, pressure became critical and the warden cancelled three small repo processes (502, 370, 213 MB) that did not cause the pressure. Collateral: the carving agent's admitted run. A process without a repo path or a repo ancestor is foreign by design and is never ended; under foreign pressure the warden still ends repo work that frees little. The gate protects the host only from repo work.
- Run 4 (C binary named rustc with a repo path, no grant, machine quiet): reported at 1,537 MB, cancelled at 8,197 MB with 2,786 MB available, pressure warn, never critical. Ended by the ceiling kind, not by the unadmitted claim: the unadmitted refusal itself has only been seen once live (a tsc of 3,862 MB at 18:4x). `memory-proof-hog.c` is the probe.
- Not proven: a cold graph load plus a build plus a browser together; an 8 GB machine; other sessions' work.
