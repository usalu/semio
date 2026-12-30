
# Document library mutation protection

29 December 2026.

Delete and purge now take the same exclusive Web Lock as the editor and hold it through the awaited Store operation. An existing editor refuses the mutation. A takeover encountering an in-flight protected mutation receives a busy response. The absence of a browser lock manager refuses the destructive action. Writer acquisition, release and loss trigger advisory presence notices. The library then queries actual Web Lock ownership and drops stale query results. Core action notifications and focus remain additional refresh sources.

The neutral Store witness covers four admission and failure cases. The native Bun tests use the real browser-tab coordinator with controlled locks to verify operation execution, another claim during mutation, release after failure, the busy takeover reply, and notification teardown. They first reproduced the missing methods and the takeover error (`20261229T224414504Z-3024-rtbei6`, `20261229T224648500Z-44537-hbtuno`). The six cases passed (`20261229T224717693Z-51535-q6uewd`). SQLite independently agreed on four admission outcomes (`20261229T224805062Z-64060-wthwgk`). The combined library, shell, protection and proven-copy run passed 26 tests (`20261229T224805058Z-64058-0nui9q`).

The live library now also has the separately tested exact proven-version copy. See `browser-copy-version-2026-12-29.md` for its remaining injected-identity collision concern. This work happened after source capture of the failed `79634` component attempt. A later source cut and actual packed browser peer and archive witnesses remain required.
