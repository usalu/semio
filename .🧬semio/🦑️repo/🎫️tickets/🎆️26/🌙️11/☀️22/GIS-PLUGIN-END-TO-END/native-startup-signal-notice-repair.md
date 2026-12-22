# Native Startup Signal Attribution Repair

Both the signed GIS Hub retry and the dedicated native MCP smoke terminated on the same live process import error. The process owner already calls `scriptProcessSignalSenderNoticeV1`, while its watchdog module lacked that export. The exact failures are in signed run `20261220T151537326Z-33351-33hgtn` and MCP smoke run `20261220T144633326Z-47236-d0hfrk`.

Added the export and English and German notices in the watchdog's authored notice catalog. A journal entry identifies the sender when available. Otherwise the message reports that the sender is unrecorded and gives the parent as process context. Signals, cancellation, process lookup and reservation custody follow the existing caller.

The language-neutral fixture failed on the missing export in `20261220T152833939Z-69951-xtl11z`. All three cases passed with the real renderer in `20261220T152902074Z-70542-77i0aw` and with independent SQLite template rendering in `20261220T152902087Z-70541-cy5hhc`. Three existing watchdog tests passed with ten assertions in `20261220T153018442Z-71605-z3yjr6`. A fresh live startup advanced past this export to the distinct native-storage funding export error.

The signed retry is `20261220T152907659Z-70602-pwlvt9`. The new dedicated smoke is `20261220T152907643Z-70601-2rl62y`.
