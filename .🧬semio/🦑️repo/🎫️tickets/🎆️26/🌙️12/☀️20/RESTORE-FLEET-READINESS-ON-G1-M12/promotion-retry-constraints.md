# Promotion Retry Constraints

Both readiness stages that install the repo set `SEMIO_REPO_INSTALL_SOURCE=green`: native does so through its bootstrap and repo-mcp does so directly. Only a stage of kind `repo` receives the sealed stage marker. Consequently, a repair keyed solely to the sealed stage marker would miss the native stage. The sealed adoption policy currently lists `green` and `heal` as sources eligible for fallback.

`promoteGroup` reserves promotion capacity around its batch. A retry that sleeps inside that reservation can starve the promoter it is waiting for. A sound implementation needs to release the capacity between busy rounds, preserve cancellation and progress, and provide each round a fresh bounded lock-wait deadline. It must not retry blocked, unstable, failed-import, or cancelled outcomes as though they were contention. The existing generic current-command tests intentionally require exit 75 on busy; new tests must cover the worker-specific source without weakening that contract.

No promotion code was changed during this inspection. At the latest check the worker reported repo-mcp working with the previous missing-export error still displayed, and collection request `11aea1380e95` remained requested.
