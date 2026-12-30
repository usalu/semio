# A document in the library had no picture

Root cause: a local interaction query that the program retired on its own (`closed`, `cancelled: true`, because the
document changed under it) was ignored unless the client had cancelled first. It held the client's one query slot for
ever, every later read answered `local-interaction.busy`, no source revision was published, and each picture attempt
failed with `fresh-history.revision-unavailable`. Fixed in `🧾️app-channel/🏠️local-interaction-query`.

Also: a document that is left now stores the picture it had already drawn (`🖼️thumbnail/🌐️browser`).

Journey 17: before, 3 of 4 runs failed with the probe bundle; after, 10 of 10 passed (`site-picture`).
Probes: `splice-thumbnail.py`.
