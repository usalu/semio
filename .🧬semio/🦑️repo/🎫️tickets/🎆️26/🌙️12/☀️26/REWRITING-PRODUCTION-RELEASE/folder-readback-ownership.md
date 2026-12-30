# Folder read-back ownership

A read-back queued for a retired session could still call its old merge port. A merge or load completing after retirement could resume the old folder writer, and a failed load could detach the old route. Recovery could acquire its input permit and start a stale load. The route now checks the active attachment before starting, after merge and history refresh, before resuming writes, and after recovery or load. A recovery permit acquired just before retirement is released.

All six scenarios reproduced the issue in 20261227T044226630Z-46970-j20w1j. In 20261227T044255201Z-50171-igho6a, all six passed with the existing browser-document and rebind tests. The combined run passed 28 tests and 248 assertions. Ajv validated the allowed side effects against the neutral cases. No end-to-end release artifact has run this path yet.
