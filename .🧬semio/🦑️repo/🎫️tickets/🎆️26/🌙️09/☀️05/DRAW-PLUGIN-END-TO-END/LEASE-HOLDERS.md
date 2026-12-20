# Darwin Lease Holder Probe

The Darwin compiler retirement probe imported a removed timeout-holder helper. It now calls `leaseHolderOfV1` in the canonical lease order owner with the same directory, resource and exclusive mode used by the typed timeout owner. The holder still comes from the live lease registry; no fallback or custody change was introduced. The stale barrel fixture now checks the current owner.

Direct module import succeeded. The lease barrel and holder-wait tests passed: 5 tests and 39 assertions, including independent Python decision checks and live holder observations.
