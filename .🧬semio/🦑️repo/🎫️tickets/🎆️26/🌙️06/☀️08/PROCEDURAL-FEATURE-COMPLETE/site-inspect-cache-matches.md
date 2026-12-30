# Inspection cache matches

Each `browserDownloadPorts.inspect` now shares a promise for the boolean `Cache.match` result for each encoded URL during that one inspection. It preserves `ignoreSearch: true`, unavailable-editor and trial gates, failed-match behavior, worker announcement and pinned listing behavior. The map is discarded when inspection completes, so a later inspection checks cache storage again. Response wrappers are reduced to booleans as each match resolves.

The neutral fixture has two editors, one shared file and one distinct startup file each. Before the change the focused test observed four matches instead of the expected three (`20261227T063657342Z-25508-suudyr`). Afterward, six focused tests passed (`20261227T063822317Z-41585-7kvm64`), including failed shared matches and a second inspection that detects a newly stored file. Seven existing browser and trial tests passed (`20261227T063836375Z-44268-ct9i9j`).

An independent Chromium fixture using actual Cache Storage observed three matches in the first inspection and three fresh matches in the second (`20261227T063755210Z-36712-l2wqmq`); a stored URL with a query also verified `ignoreSearch`. The reduction for this fixture is one match, from four to three, not a latency measurement. Scoped `repo limits` reported nothing near or over. No native build or Pages write was run.
