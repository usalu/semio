# Native Published Fleet Heads

The ordinary worker status report now sends its exact tree-plan origin roster to the already running native worker over a bounded stdin request. Rust reads physical published heads through the same checked Workspace authority on macOS, Linux and Windows. It uses the actual opened record, checks its physical type and byte length, refuses links, ignores diagnostic filename hints, and never opens an unrequested origin. Journal publication replaces the name atomically, so the reader keeps the selected descriptor for the whole read. The existing worker stream still emits early readiness without waiting for the roster. A closed native decline uses the retained observer for unusual Store conditions. Cancellation still terminates one owned process. The worker enrichment Rust source is shared independently and was not changed by this patch.

## Why Batch

The previous release already used Rust for view comparison, enrichment, memory and rendering. One observed real report spent 588 ms on retained published heads while other concurrent tree-plan reads took 727–817 ms and view comparison took 2.97 s. An initial standalone Rust port matched 19/19 physical heads in every paired read. Reopening pathname metadata was slower. Using the established opened-record authority with one physical metadata read reduced native latency, but the additional child still made isolated local public heads 3.30 → 12.85 ms and real-Store physical heads 49.27 → 58.47 ms. Mixed-binary isolated public wall medians were 122.49 → 150.94 ms. These measurements do not support deploying the extra child. The batched implementation removes that launch and preserves the same exact roster and distinct completion frame.

## Verification

Frozen standalone debug subject f01575709df1eb2bc150741884f9b822f34a6999cb9d53cd3ba334ad1c279378 passed 12 physical/retained/Ajv cases, exact paired English and German tree results, replaced record contents, oversized input and the authored blocked-pipe deadline. Seven direct physical live pairs matched all 19 origins, and seven local pairs matched all 19 seeded origins. Four additional live public pairs produced all 15 matching trees in three samples; the fourth produced zero exact trees while reporting the same 15 origins. That sample did not identify which facts changed. The synthetic held fixture kept all its equivalent state fixed across pairs. The Workspace portion of the final read primitive cross-compiled to Windows x64 GNU LLVM and Linux ARM64 musl metadata. Actual Windows process execution was outside this scope.

The scoped physical source audit passed for macOS, Linux ARM64 and MSVC Windows x64, with no excess or missing generated compiler inputs in the observed CLI and filesystem Workspace units. Windows CLI observed 179 files and 2,547,646 bytes. Windows Workspace observed 11 files and 156,954 bytes. This check reused the matching target configurations and audited current physical files.

The batched candidate 0d95d36447e237b22564a05be9b44341f9d3f3f90679c0fcc12039528fcdb5ab linked from the current lock under a 3,072 MiB grant. Cargo reported 57.59 seconds. All eight authored materials matched the SHA-256 witness before and after the link. Ordinary public runtime handling selected the batch through its canonical executable capability. A separate installed-launcher check still served all 18 live workers using the retained head path. The native capability was observed on the frozen candidate only.

The final product-worker wire suite passed the same 12 neutral cases against the retained TypeScript observer and independent Ajv. The actual work stream published readiness while stdin was intentionally withheld and exited 124 at its authored deadline. Physical record replacement, oversized input and cancellation disallowed partial head success. Six paired English and German public runs matched the complete tree differences and verdicts. A malformed selected head preserved readiness and the retained invalid-tree outcome in both languages. An absent reference completed without a native head request.

## Timing

| Measurement | Retained | Native batched |
| --- | ---: | ---: |
| Public local heads phase, six pairs | 3.70 ms | 3.90 ms |
| Public local wall time, six mixed-binary pairs | 135.60 ms | 154.34 ms |
| Same executable local workers reader, seven warm pairs | 12.229 ms | 11.748 ms |
| Mutable shared Store public heads phase, six pairs | 514.5 ms | 624.0 ms |
| Mutable shared Store public worker-tree phase, six pairs | 1,153.45 ms | 920.1 ms |
| Mutable shared Store public wall time, six mixed-binary pairs | 2,649.85 ms | 2,964.79 ms |

Batching recovered most of the local overhead of the initial standalone child. The same-executable local difference is small. The public mixed-binary control compares the older optimized release with the new unoptimized debug link. The shared Store timings varied enough that these samples do not establish an end-to-end speedup. All 12 public shared Store calls exited 0 with 18 worker rows. One pair had zero comparable trees in both variants. The other five had 16 in each, with 76 of 80 matching exactly. Only the time-sensitive verdict differed in the remaining four. Three separate probes of the actual batched physical head frame matched all 19 origins each against the retained observer.

The direct same-executable shared Store diagnostic was incomplete. Its separately invoked journal/worker readers reached the retained failure path in both variants, although both still produced the expected published-head phase. Its whole-reader times were excluded. The initial focused TypeScript check was interrupted by host resource protection. The shared admitted TypeScript check is tracked separately.

[Authored materials](native-fleet-published-heads-materials.txt)
[Physical neutral fixture](fleet-published-heads-cases.json)
[Wire and oracle exercise](verify-fleet-published-heads.mjs)
[Public bilingual fixture](verify-fleet-published-heads-public.py)
[Same-executable measurement](measure-fleet-published-heads-same-subject.mjs)
[Live Store measurement](measure-fleet-published-heads-live.py)

The combined 11-root TypeScript check found no direct Fleet reader diagnostic. Its owning transitive shared-worktree resilience check and unrelated fixture types were corrected by their owners for a fresh combined run.
