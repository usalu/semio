# 🚨️ The hub has less than 20 GiB free: what to stop, in what order (29 December, 23:35; steps 3 to 5 renewed 30 December, 03:55)

**In short:** first stop what fills the memory, because swap is what eats the disk. Then archive run records. Nothing here touches a program of the user, the sync, the mesh or the shared store.

**Kurz auf Deutsch:** Zuerst das beenden, was den Arbeitsspeicher füllt, denn die Auslagerung frisst die Platte. Danach Laufprotokolle archivieren. Eigene Programme auf dem Rechner, der Sync, das Mesh und der gemeinsame Speicher bleiben unberührt.

Look first: `df -h /` and `sysctl vm.swapusage`. The memory guard starts cleaning by itself at 25 GiB and cleans hard at 15 GiB: look whether it is already at work before you do anything (`~/Library/Caches/semio/host-capacity/warden/disk-watermark.json`, field `gc`).

| # | Step | What it can bring | How | What it costs |
|---|---|---|---|---|
| 1 | Start nothing new on the hub: no type checks, tests or landings | stops growth | word to all sessions | landings wait |
| 2 | End own waiting tests, loops and watchers of our sessions | little, but no loss | each session its own | nothing |
| 3 | ~~End the graph read~~ | nothing, none runs | since 00:21 a rule keeps new ones from starting while swap is this full | |
| 4 | Nothing by hand: run records are packed by themselves | about 0.8 GiB more (03:50: 1,011 MiB still plain) | the background clean-up does it, every 20 minutes or so | read one with `gzcat` |
| 5 | Type check cache, **only** entries whose folder is gone | little: 855 MiB are left, nearly all of folders that exist | a collector with this rule is on its way; the script `typecheck-cache-orphans.py` only reads | those checks compute anew |

**No longer worth a look** (state 03:50): closure files (packed, 470 MB, own limit 512), the counter `cas-hits` (folded, 2 MB), graph read.

**Do not stop, even then:** the sync (`replica`), `mesh`, `relay`, `worker-status`, the cache service. The cache service already drops what it cannot hold; without it the machines are without their cache.

**Do not touch:** `/Users/Shared/semio-store/v1`, the six old package groups (still linked), worktrees and stages of others, `fseventsd`, `nesessionmanager`, Spotlight, GitKraken.

**Not certain:** whether ending processes gives disk back. macOS removes swap files only when they become empty. *Measured 03:45:* swap 25.4 of 27 GiB, `fseventsd` 34 GiB of memory, **Spotlight's `mds_stores` 10 GiB (4.3 at midnight)**, `nesessionmanager` 7.9. *Not tried:* steps 3 and 5.

**The one step that helps lastingly belongs to the user:** restarting `fseventsd`, see `for-the-user-restart-2026-12-29.md`. Since this night there are three system services that hold about 52 GiB together; restarting the Mac settles all three at once.
