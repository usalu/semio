# Blob fetch cancellation

`fetchWantedBlobBytes` accepts an optional abort signal. Cancellation aborts the route fetch without starting the cross-tab fallback, closes a pending broadcast channel, removes the listener and also settles while a store read is pending. The existing route timeout and no-signal call form remain.

The focused neutral cases passed for route, channel and pending store-read cancellation; native `AbortSignal.any` independently verifies the pre-aborted reason. The final Bun run `20261226T195303354Z-86087-utsjkr` passed four tests and 18 assertions, including both no-signal paths. The original implementation did not settle the cancellation test and was stopped after exceeding its test timeout.
