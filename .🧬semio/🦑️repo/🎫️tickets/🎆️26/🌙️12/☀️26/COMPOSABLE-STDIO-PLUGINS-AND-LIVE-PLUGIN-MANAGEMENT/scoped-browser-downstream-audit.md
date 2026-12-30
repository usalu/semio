# Scoped browser downstream route

The six-command plan records the exact script registrations and prerequisite ordering, with a SQLite-backed vector test. It is intentionally not connected to the release gate. The standalone script launcher has not been shown to issue the process invocation envelope required by the publication and Hub entrypoints: their `receiveScriptProcessInvocation` rejects a missing envelope. The existing ticket verifier does not issue one.

With an issued invocation, publication forwards it to the canonical generation/check classes, which acquire their publication lease and stage atomically. The mounted check derives compiler admission control from its invocation and acquires retained snapshot custody. These guards do not establish that a standalone script call has equivalent root capabilities or target ownership. A supported scoped root that supplies those capabilities remains necessary before activating this route. The existing graph-backed gate remains unchanged.

The fixture test passed in `20261229T131558748Z-63700-b6wp9l`. No downstream build was started.
