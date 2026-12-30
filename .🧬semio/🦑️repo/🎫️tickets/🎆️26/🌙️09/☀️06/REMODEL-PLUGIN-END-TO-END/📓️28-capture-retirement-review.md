# Retired folder capture review

No concrete eviction or stale-identity defect was found in the reviewed source. Capacity eviction selects only entries whose state is null; that state is set by the custody retirement callback after physical retirement, while an in-flight submitted writer retains its state until its terminal path. The operation key includes space, document, client and request; a mismatched permit and replacement client cannot claim the original route.

The existing worker-wire, exclusive-custody and client suites passed 21/21 tests with 234 assertions. The capacity test exercises a full roster of retired routes, and the in-flight write test separately exercises close and cancellation; they do not combine eviction pressure with a simultaneously blocked write. No production code was changed.
