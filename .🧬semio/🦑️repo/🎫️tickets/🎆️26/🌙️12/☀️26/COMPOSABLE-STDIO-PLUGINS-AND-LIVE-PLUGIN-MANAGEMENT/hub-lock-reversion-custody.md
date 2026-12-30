# Hub lock reversion custody

The requested observations are a full 5,342-package lock hash beginning `252808f4deef1e2d` and later 5,289-package hash beginning `6c52cabe0d424d46`, with reported reversion times 19:24:36 and 20:19:10 UTC. They do not identify a writer by themselves.

A read-only scan of local run records found the sixth registered producer `20261229T194115042Z-65071-4zrm0p` and a separate Lowpoly `components describe lowpoly --profile release --facet browser --snapshot-sources` run `20261229T192525053Z-37598-lnk5zc` alive at the later time. Their retained logs show source admission and lock-current activity, but no explicit live Hub lock write or matching lock-refresh message. Temporal overlap is not causation. The Lowpoly run began after the first reported reversion and cannot explain that earlier event through its own start.

A read-only `repo replica conflicts --json` query filtered for `🌎️hub/Cargo.lock` after 18:00 UTC yielded no conflict records (20261229T203044150Z-41125-4zcj2y). That is not evidence against a nonconflicting replicated put. Local replica status was ready (daemon PID 67667 at observation); it does not identify a particular file writer. Existing snapshot machinery may refresh a lock inside its snapshot, which does not alone imply writing the live lock.

No actual operation journal entry, writer PID or origin was established for either reversion. Root cause remains unresolved; neither release writer, sibling task nor replication can be blamed on this evidence. No lock, peer state, source or cache was changed and no build was started.
