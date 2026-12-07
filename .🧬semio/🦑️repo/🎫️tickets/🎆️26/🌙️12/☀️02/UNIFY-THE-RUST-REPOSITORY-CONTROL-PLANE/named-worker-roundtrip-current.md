# Named worker failure reporting and round trip

## Enrolled execution

The public profile test on g1-m17 stopped at the cache health check. After authenticated cache probes recovered, g1-m15 advanced to scheduler admission and returned zero eligible workers. A lightweight doctor reached g1-m12, which rejected the action with `pressure-warn`. These attempts returned status 2. Checkout liveness, signed scheduler load, action requirements, and admission were sampled separately.

An authenticated operator observation then found g1-m07 ready and current through the requester's 18-origin cut, with 3,287 MiB available for the test's 3,072 MiB default. The ordinary public named request `20261206T052705738Z-36623-6o9qcw` was accepted and delivered progress from g1-m07. The worker reported 13 passes, zero failures, and a passing suite. The requester exited 1 because the publicly requested plain-text worker result lacked the structured receipt the requester subsequently required.

After correcting the receipt request, g1-m07 and g1-m11 each lost eligibility at scheduler admission. A new authenticated observation found g1-m06 ready with 4,198 MiB and immediately submitted one named test. The worker accepted the operation and returned its own readiness timeout before running the test. Later exact observations found no eligible alternate, including one with a 1,536 MiB reservation for the profile suite whose measured test-file grant was 768 MiB.

Independently, the ordinary `repo test-file --json` request `20261206T052205630Z-77739-47oldx` captured a physical source snapshot, automatically placed the same file on g1-m07, and exited 0 with a structured receipt identifying g1-m07, 13 passes and zero failures. Both the worker's and requester's snapshot guards reported that the 63 used inputs were unchanged. This was the automatic remote route for the profile fixture. The local doctor control also exited 0.

## Receipt correction

Public `fleet run … test-file` now requests a structured worker result even for the plain argv shape used by the dashboard launcher. It verifies the result against the local requested paths and the existing file-result schema. After verification, the existing formatter supplies the human summary in the selected language. Explicit JSON stays structured, and a missing or invalid receipt reports the same verification failure in English or German with exit 1. The machine-to-machine wire entry supplies its own arguments and still returns its transport result to its own verifier.

The schema-backed bilingual test stages the production request and makes its worker fixture return structured output only when asked. It reproduced exit 1 before the fix. The final focused command suite passed four tests and 99 assertions, covering both text and JSON, missing and invalid receipts, and native-source wire contracts.

## Scheduler attribution and native output

The existing scheduler preparation change uses authored `google.rpc.ErrorInfo` to distinguish a CAS failure in `CACHE_CHECK` from worker refusal. Its local integration fixture traverses a running scheduler and gRPC with an injected CAS 503. It proves bilingual preparation reporting, terminal schema validity, and zero assigned or refused workers.

The final guarded suite passed 125 tests with 1,703 assertions in 19.36 seconds across ten files. It used the frozen native actor `df8a4c15012a0ba28c9404e3469bbafa0ff535e3f8270e8b11cdfb9c28737522`. The actor cases cover partial UTF-8, the deadline on a silent final read, ignored late pieces, physical native readiness, and independent Python stream vectors. A separate exact-actor run passed eight process tests with 107 assertions, including two real local worker processes, pinning and stream reattachment. Both runs used absolute artifact roots. Preliminary retries with relative fixture paths produced invalid local process environments and were discarded after the absolute-root reruns.

The scoped TypeScript compiler request remained in the host capacity queue for more than four minutes and was cancelled before admission. TypeScript transpilation of both changed files reported zero syntax diagnostics.

See [scheduler preparation](native-named-fleet-preparation-reporting.md) and [native requester output](fleet-native-output-requester.md).
