# Cache GC Descendant Guard

The observed dry-run proposed the live managed .cache/b image tree as a stray. No garbage collection was executed during this investigation.

The existing cache GC runner accepts stray discovery results without excluding declared root overlap; its stray row was created without the per-unit mount guard used by guarded rows, so a mount appearing after initial discovery was not rechecked. Mount discovery also silently returned an empty set on read or command failure.

Guarded candidate stage: .cache/gcs1. It rejects a stray overlapping a declared root or workspace, resolves candidate and mount aliases, holds a candidate when mount discovery or resolution fails, and marks stray units for mount checks at observation and before removal. On Windows without an injected mount provider it fails closed. It adds regression cases for root overlap, missing mount visibility, and a mount appearing during the scan. Both staged TypeScript files pass Bun syntax transpilation; the GC tests were deliberately not run.

This is not ready to land. Review and test declared-root resolution errors and mount appearance timing. The separate regular retirement and undeclared target rows currently also pass no mount guard; they require an equivalent safe ownership and mount review before any broad GC can be considered safe. Cross-platform real mount enumeration and the supported test harness remain unverified. Keep GC disabled until all removal paths are covered and tested.

## Follow-up

An isolated Bun harness executes the exact staged guard functions with controlled path and mount inputs. It passes declared-root equal, ancestor and descendant cases, unrelated siblings, descendant and aliased mounts, no records, enumeration failure, unreadable mount, unsupported Windows, and a mount introduced between observations. It never calls collection or GC. An empty mount sample now fails closed. Declared-root canonicalization errors also fail closed except for nonexistent roots.

The stage now adds the same observation and pre-removal mount guard to ordinary retired and undeclared rows. These integration paths and all existing fixture assumptions about empty injected mount lists remain unverified; the integration test containing a real collector must not run against live data. The mount table is still a point-in-time check and cannot by itself eliminate a concurrent mount after the last check; review the necessary mount ownership/lease coordination before landing.

## Coordinator Resampling

The scoped verifier read snapshot 1797043018788-000000-g1-server and 14,189 bounded subsequent events. It found two runner variants: local/stage base e4c20ed8bc7d74db82d1aa32865f6e777568faf5961d568250a769670da02517 and peer 5bbc0ea83ae1a710852e85f34e72d2a638394c2b3efdc74570f7393d30884847. The stray test base matches the peer. The exact peer and live bytes and head cursors are retained in generated/gcs1-peer-1027.zip.

A separate guarded .cache/gcs2 stage composes all five peer differences onto the local guard stage with uniquely matched contexts. It preserves the peer's Windows unlink correction, elastic image status and delegated error reporting. The independent extracted-guard Bun harness passes again on gcs2. No live GC was executed. This is not a land approval: the land base is the local e4 bytes, and mount concurrency and collector integration still need proof.
