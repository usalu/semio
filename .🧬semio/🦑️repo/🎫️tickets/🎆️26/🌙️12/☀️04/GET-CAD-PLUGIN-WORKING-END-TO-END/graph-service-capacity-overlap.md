# Graph service capacity overlap

The service allows four concurrent plans. Startup previously demoted the grant independently of active plans, and each plan independently rebuilt and demoted it, ignoring failed rebuilds. In-host capture and keying still use memory even when graph slices have separately admitted workers.

A shared coordinator now serializes startup, rebuild and serving transitions, counts pending and active plans, keeps the full grant until the last plan settles, and refuses planning on failed or uncertain rebooking. Cancellation of one waiter cannot cancel another; the final waiter aborts an outstanding rebook. Explicitly disabled capacity continues without a grant.

The language-neutral overlap cases use SQLite as an independent counter oracle. The direct repository ticket runner `check-graph-service-capacity.ts` passed the existing service-capacity suite (6/6) and overlap suite (5/5), covering startup races, overlap, cancellation, refusal, uncertainty and disabled capacity.

Read-only host descriptors identify PID 9311 as the live checkout graph host `host-10198a7186c5`, and PID 1872 as the distinct snapshot-root host `host-1182ac6f45d4`; both report implementation 315923… . The live host log reports a reload attempt, demonstrating it reached its service loop. The absence of `servingSinceMs` in PID 9311’s graph-service grant does not establish which historical implementation or serving call it ran; no process was restarted or signalled.

## Pending admission cancellation

A cancelled final waiter previously waited for idle demotion behind unresolved initial admission. Its cancellation now returns promptly while the serialized demotion remains queued: a later grant is demoted only if no new waiter is active, and an outstanding rebook is aborted but retains transition custody until it settles. A surviving waiter remains funded.

The new unresolved-grant test failed against the earlier code and passes with this change. The direct repository runner passed 6/6 existing service-capacity and 8/8 overlap tests, including delayed admission, surviving waiters and delayed rebook cancellation. The neutral count vectors are checked by SQLite.
