# Securing the own folders on g1-m14 (31 December 2026, 14:33) – prepared, not run

## What lies there (its published record of 14:27; counts were cut off, so all are lower bounds)

| Folder below `.cache` | At least | Files | What it looks like |
|---|---|---|---|
| `native-mcp` | 1.21 GiB | 32,075 | work on the MCP gateway: `src` with its own `.git` data, traces, an index |
| `fleet-view-tests` | 0.35 GiB | 37,245 | a copy of plugin sources |
| `live-tree` | 0.19 GiB | 16,897 | a source tree frozen on 25 December |

Nobody of us has looked inside; the names come from the record. Together probably about 2 GiB; 37.7 GiB are free.

## Is it in danger?

- The cache ledger on live names all three as "ignored", so `repo cache gc` leaves them.
- On live the mesh's clean-up leaves them too. Whether the mesh installed on g1-m14 already does is not known. It cleans only below 24 GiB (some steps 28) of free disk.
- A new sync program needs no room there. The danger is a clean-up afterwards, or a way back that lays the tree anew.

## The commands (to be run ON g1-m14, by a person or a session there)

The mesh cannot do it: it shows nothing below `.cache` and has no copy verb.

1. Clone into the home folder. On APFS a clone needs almost no room and takes a minute or two:

```bash
mkdir ~/own-folders-2026-12-31 && cp -cRp ~/Documents/semio/.cache/native-mcp ~/Documents/semio/.cache/fleet-view-tests ~/Documents/semio/.cache/live-tree ~/own-folders-2026-12-31/
```

2. Proof: prints nothing when both sides are the same. Links that point nowhere are reported; that is no loss.

```bash
for d in native-mcp fleet-view-tests live-tree; do diff -rq ~/Documents/semio/.cache/$d ~/own-folders-2026-12-31/$d; done
```

- **Touches:** only the new folder. The originals are read.
- **Way back:** delete the new folder `~/own-folders-2026-12-31`.
- **Protects against:** clean-ups and a tree laid anew. **Not against** a broken disk; for that a copy on another machine is needed.
- `mkdir` stops the command if the folder exists already, so nothing is overwritten.
- If somebody works in these folders meanwhile, the proof shows the files that changed.
