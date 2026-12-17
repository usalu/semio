# Offload reason integration

Restored the policy export from the authored Reason enum and added the six already recorded diagnostic causes (deadline, requeue, operation-lost, breaker-open, silent, unreadable-result) to the enum and English and German messages. Existing metrics already declare each cause.

Managed Bun focused tests for the closed reason catalogue and pinned fallback passed: 2 tests, 156 assertions. The first attempt encountered installed TypeScript drift during dependency relinking; the retry after the sealed snapshot refreshed passed.
