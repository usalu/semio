# Service refusal sentence linkage

ShellHelpers/🗯️fault-sentences imported serviceRefusalSentenceV1, absent from the live refusal module. The existing localized mapping is now the one canonical serviceRefusalSentenceV1(message, locale); serviceRefusalTextV1 delegates to it only for Error values, preserving existing English/German copy and returning null for non-Error values. The previous existing fixture incorrectly marked inference.capacity as untold although the live mapping already returned the busy message; that expectation was corrected.

Neutral classification vectors and SQLite oracle were red on the missing named export in 20261228T162103188Z-70231-ju3bl2. Focused new and existing tests passed 6 tests / 39 assertions in 20261228T162132879Z-71918-g5eh0i. A direct import and call through production fault-sentences passed in 20261228T162138459Z-72193-qoxrg9. No build was launched.
