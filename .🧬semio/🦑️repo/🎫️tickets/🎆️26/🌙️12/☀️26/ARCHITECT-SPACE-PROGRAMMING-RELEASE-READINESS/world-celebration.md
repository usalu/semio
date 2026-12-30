# World3d celebration ownership

The drop handler now uses the existing per-window celebration store and its begin/observe lifecycle. The store is passed through the existing core and provided inside WorldCanvas to its mesh consumers; the stale global call and obsolete baseline ref wiring are removed. A second store remains independent and retirement clears stamps.

The neutral fixture and actual store use SQLite as an independent set-difference oracle. The linkage check failed before the repair (20261228T143912091Z-611-9bhqor) and the suite passed 2 tests and 9 assertions afterward (20261228T144021160Z-3793-ag9od6). TypeScript parsing of the four changed files passed (20261228T144030453Z-4278-zzjeba). This does not establish a rendered GPU scene; the separate Shell import smoke is in progress.
