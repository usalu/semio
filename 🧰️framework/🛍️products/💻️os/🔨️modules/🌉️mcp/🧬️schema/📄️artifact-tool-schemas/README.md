# Design Notes

## Preserved Source Rationale

<a id="source-notes-31"></a>

### 🦀️.rs:31

🌎️ What `artifact_open` binding a HUB document reports back: which plugin's guest now holds this
document as its session document, on which authorized surface, and whether a mutation committed
against it can actually leave the process. `null` for a folder artifact and for a hub document
the hub authorizes no execution target for — neither of which has a hub surface at all.

🧭️ `writePath` is a FACT the agent is owed before it spends a mutation: `open` means the
document's own actor and socket are up, and any other value is the reason they are not, in the
words of whatever refused. An agent that reads a closed write path knows its edit would commit in
a guest and reach nobody.

<a id="source-notes-121"></a>

### 🦀️.rs:121

🧊️ `packBase64` is the current snapshot pack, materialised by whatever holds the document (probe store or installed
program). `historyBasePackBase64` is the pack the `.spr`
event log in `sprBase64` replays onto, fixed for the life of the document and never the current state; the two travel so
the persisted document stays comparable with its export. All are document-authored, so they travel only inside
`untrusted`; an oversized value is replaced by a paged-result summary. The sizes beside it are the gateway's own
measurement.
A document no installed program holds answers without `packBase64` and `packBytes`: `packUnavailable` carries
`PLUGIN_UNAVAILABLE` in English and German, and the stored history base and event log stay readable.
