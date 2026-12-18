# Fleet host summary import repair

The recorded promotion failure named `🚢️fleet-status/⌨️command/🟦️.ts`'s missing `../🖥️hosts/📇️summary/🟦️.ts`. No matching export or relocated module existed in the checked tree. The existing hosts command already owned the real system readers and collector, and `hostsTextLinesV1` already provided the localized report title.

The missing module now collects those same facts through the exported existing system readers, validates the host report, returns its real localized title and includes source failures. A missing store returns the actual refusal rather than a fabricated empty fleet. It retains the caller's existing four-argument signature and allows an injected reader for a portable test. The focused managed Bun test passed one test with six assertions in English and German; no native build or promotion was run.
