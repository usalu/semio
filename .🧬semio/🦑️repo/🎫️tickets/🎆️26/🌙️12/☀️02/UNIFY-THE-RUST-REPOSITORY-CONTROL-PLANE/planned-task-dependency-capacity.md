# Planned Task Dependency Capacity

## Live observation

The public client command `repo run @semio-tech/repo-client:dev -- --version` held a 2,574 MiB, one-job execution reservation while its tree measured 576 MiB. The capacity row had no lent timestamp. The matching lease records showed its child PID 26442 (task 32) waiting for the dependency image held exclusively by setup PID 85927 (task 25). The scheduler had admitted the graph and task before the door requested the full capacity. The child was waiting on the dependency receipt reader, before compilation. The original captured capacity and lease rows are in the ticket's generated evidence.

## Change

The verified invocation plan now tells the execution door whether the planned command needs dependency storage. With a quiet live grant, a dependency-backed execution waits for a shared entry in the existing native dependency-image queue under the same issued Original control that the command subsequently uses. It releases that entry before it requests the existing fair capacity upgrade. The command still acquires its own dependency image and verifies physical custody and the receipt. This ordering avoids holding a dependency image while waiting for execution memory. A writer that arrives between the readiness check and the command can still make the command wait under its ordinary custody rules. The readiness check makes no claim about later state. Plan-only and other commands that do not need the dependency image skip the check. The upgrade algorithm, request sizing, arrival and cancellation rules are unchanged.

## Verification

The planned grant and shared image tests passed together on the pinned Bun through `repo tools exec --light` (24 tests and 119 assertions). The added language-neutral vectors use SQLite to independently determine whether each phase waits and whether it upgrades. The production implementation uses the actual isolated SQLite kernel lease and capacity ledger. A writer and dependency reader held the reader at the 512 MiB quiet grant. When the writer released, a peer reservation forced the full request to enter the normal capacity queue. A second exclusive image writer acquired the resource while that upgrade was queued, proving that the readiness lease had ended. The upgrade kept the quiet grant's original arrival and grew to the ordinary execution request after the peer released. A separate cancellation preserved the exact Original reason with the grant still quiet and the reader withdrawn. A command without a dependency reader grew on its ordinary route despite the held dependency writer.

The active live client started before this change and its observed writer wait ended independently. It subsequently entered another graph read in the source-materialized invocation. The fixture establishes the new reservation behavior; it does not time the live client after this source change.
