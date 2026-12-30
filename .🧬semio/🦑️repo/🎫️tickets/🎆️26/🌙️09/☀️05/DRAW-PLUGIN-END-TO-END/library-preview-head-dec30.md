# Library preview head freshness

After a new saved head, the browser store returned the previous head thumbnail, and the mounted row continued to show that thumbnail while its read was pending or failed. The store and mounted regression both failed on the previous behavior.

Thumbnail reads now return bytes with their saved revision only when the stored thumbnail generation matches the current head in the same transaction. Old thumbnail bytes remain stored. A visible row clears and revokes its displayed image on a newer-head cue, while duplicate same-revision cues retain it; bounded visible-only reads and stale-result checks remain in place.

The neutral fixture specifies old and new pictures. SQLite independently validates the stale-result expectation, and Ajv validates the thumbnail-view schema. Three isolated mounted preview tests passed, including visible-only reads, bounded/coalesced work, duplicate cue, pending reads, new cue and fresh picture. The browser-store root suite passed 19/19 with 215 assertions.

The full DocumentLibrary mounted suite is currently blocked by concurrent, unintegrated custody references requiring store.readCustody. The saved-picture tracker fixture was updated to the actual live-export and capture-proof contract. This exposed two production scheduling defects: reopening an already pictured head unnecessarily exported again, and same-store writes were not observed because the tracker subscribed without local notifications. The tracker now requests unpictured heads and listens locally. A delayed export test proves that only revision 2 can be published after revision 1 is superseded; duplicate-save and reopen tests prove no redundant export. Saved-picture suite: 8/8; thumbnail component suite: 29/29.
