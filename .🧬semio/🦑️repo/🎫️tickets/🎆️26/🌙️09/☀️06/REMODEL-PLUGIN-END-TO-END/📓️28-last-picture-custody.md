# Saved 3D opening picture custody

The folder-backed World3d LastPicture keeper previously finished and stored a derived picture after its writer lease had been lost or its document had become dirty. The production component reproduced all three cases when the records list was paused after compression. It also wrote the stale result when writer ownership had been lost and regained before the records list returned.

The capture now holds the exact folder path, document, client, writer version and shown scene revision. It checks them after storage estimate, archive read, SHA-256 and compression, and immediately before issuing the existing records write. A saved-head change, opening transition or viewport resize invalidates pending work. A lost capture schedules another quiet check; a duplicate unchanged writer notice does not interrupt the current capture. The actual opening view continues to require the exact saved archive digest to show a read-only picture.

The two focused suites passed 21 tests including the six neutral rows. Independent SQLite JSON evaluation matched the eligibility outcomes. Red run `20261228T101827664Z-63207-5do3fy`. Green run `20261228T101944413Z-67115-u45nyb`. Oracle run `20261228T102024152Z-68649-v8udk1`.

The test uses the real keeper with a controlled records port and placeholder component canvas. It proves scheduled-writer invalidation. It does not establish an authenticated native render-to-archive binding, the BrowserStore gallery producer, or new authored product browser coverage.
