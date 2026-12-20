# Native No-Append Refusal

The Darwin compiler setup imports `readNativeNoAppendFundingRefusalV1` and its scoped model test mocks it, but no implementation or issuer of that name exists in the current framework. `runNativeFundedImageV1` records the original failure, starts settlement, and either settles an authentic retirement or retains funded-child custody; it does not issue evidence that a funding failure preceded journal append, nor bind an error to the original parent lease.

The current setup retries only after this supposed evidence identifies the parent lease. An ordinary error cannot establish that fact. A safe restoration requires the funding owner to issue private evidence at the actual pre-append boundary and the settlement owner to authenticate completion before the retry; alternatively the caller can propagate failures until that authority exists, with the retry feature unavailable. No placeholder or fabricated receipt was added.

The unreachable retry consumer and its mocked credential fixture were removed. The existing single-attempt provisioning owner now propagates the original failure while preserving its authentic adoption and cleanup operations. The Darwin setup module loads; the focused fixture passed 2 tests and 38 assertions, with SQLite as an independent decision oracle.
