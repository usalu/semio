# Document Library preview refresh

The Document Library receives thumbnail publication through its existing browser-store event channel. Each publication formerly reloaded the catalogue, and each row's fresh entry object caused its preview to be fetched again. The 50-document component fixture reproduced 50 preview lookups after an independent store client published one thumbnail (`20261228T012905120Z-46274-jteeey`).

The preview component now follows its stable document ID and reads after a store event for that ID. It discards superseded asynchronous reads and releases the prior object URL on replacement or unmount. The unchanged catalogue update path still handles document metadata. The JSDOM fixture uses two actual BroadcastChannel clients and the repository store and verifies a single preview read, rejection of a delayed older result, one object URL allocation, and its release. All 27 Document Library and thumbnail tests passed in `20261228T013106003Z-62919-4z859k`.

This improves the refresh path that a saved Energy preview will use. The native Energy preview producer and the archived saved-head input remain separate work. The [saved-head browser evidence](saved-head-browser-evidence.md) records the current distinction between the prototype demo's worker download and the Document Library's source.
