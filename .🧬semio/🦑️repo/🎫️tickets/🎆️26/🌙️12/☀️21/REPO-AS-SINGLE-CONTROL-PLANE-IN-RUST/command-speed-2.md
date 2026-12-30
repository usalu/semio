# 🏎️ Speed of `repo tools verify` and `repo fleet status` (2026-12-22, macOS, 16 GB, 10 cores, loaded host)

## Where the time went (installed generation 8d6e11ef)

`tools verify`, one warm run of 4.5 s (`SEMIO_REPO_PROFILE=json`, stamped output):

| step | time |
|---|---|
| mesh ensure (roster on NFS) | 370 ms in that run, about 30 ms otherwise |
| planning, registry, runtime locations | 1-3 ms |
| preparing rows on the main thread (archive receipts hashed one after another) | about 75 ms |
| 28 of 30 rows | printed by 363 ms (progress on stderr only, table at the end) |
| chromium (Playwright probe in Bun) | row at 460 ms |
| tectonic through a Bun broker behind the capacity gate | about 3.0 s of the 3.5-4.5 s (two Bun processes, capacity admission 2.4 s, lease store) |
| assistant script | 8 Bun processes of 30-60 ms; one call for all eight takes 60 ms |

Under load (about 10) the installed command took 3.1-15.9 s, and tectonic was reported as failed ("did not answer within 15 s"), so the table said 15 of 30 differ instead of 14.

`fleet status`: 414 ms of 415 ms were inside the command, waiting for the 400 ms interactive budget. Six of 16 sources (broken, health, fleet, workers, memory, rates) miss it on the NFS store; nothing was printed before the end.

## Changes

- Tectonic is verified natively and read-only (receipt, binary digest, `tectonic --version`); the Bun custody broker is gone.
- Probes run 8 wide, receipts are hashed inside the parallel jobs, one assistant script call answers all assistant rows, rows are printed in table order as soon as all rows above are known.
- Digests are remembered in `.cache/f/tool-digests.json` by (device, inode, size, mtime, ctime), only for files unchanged for 2 s; any change, replacement or link is read again.
- `fleet status` names the missing sources on stderr after 80 ms (en, de); facts and stdout unchanged.
- Repaired stale tests of the fleet status readers (they had not compiled): import of `Q`, dashboard rendering and capacity part in the corpus test, the missing entry file in the sealed fixture.

## Numbers

Same day, installed and test build alternating, load 7-16. Total (first output), medians. "Cold" is the first run after a 100 s pause, three times each; for verify the test build also started without digest memory. The OS file cache could not be emptied.

| command | installed warm | test build warm | installed cold | test build cold |
|---|---|---|---|---|
| tools verify en | 15.2 s (134 ms) | 0.56 s (143 ms) | 10.9 s (189 ms) | 1.13 s (385 ms) |
| tools verify de | 13.8 s (202 ms) | 0.59 s (232 ms) | - | - |
| fleet status en | 448 ms (412 ms) | 457 ms (98 ms) | 477 ms (432 ms) | 455 ms (117 ms) |

At load about 6 the installed `tools verify` took 3.1-3.6 s warm (7 runs: 4.2-15.9 s under the later load). The English verify table is byte-identical; the German one differs only in the tectonic row and the total (installed: timed out). Ctrl-C during the probes: exit 130 within about 0.1 s, no child left (up to 16 running at the interrupt).

## Open

- The measured binary is an unoptimised test build; it is not installed.
- `capacity status` took 324 ms with the test build against 148 ms installed. No capacity code was changed here; cause not established.
- `claim list` (about 0.3 s, NFS) and `fleet why-not-ready` (about 1.8 s without any output) are unchanged.
- `fleet status` still spends the 400 ms budget on the NFS store. A local copy of the store readings shown with its age would remove that.
- chromium remains the slowest verify row (Playwright in Bun); not cached because the host requirement check cannot be invalidated by file identity.
- `fleet status --section=leases|capacity|backlog` delegates to Bun and exits 1 with a router error (installed binary).
- Assistant app rows show the pin as found version although another version is installed (unchanged "any version" rule).
- The Rust sealed reader skips entries whose source file is gone, the TypeScript twin does not.
- The crate is still named `semio-framework-print-tectonic-custody` (renaming changes Cargo.lock).
- The TypeScript twin of `fleet status` prints no progress line.

## Round 2 (2026-12-22)

- `capacity status`: no fair optimised comparison. The optimised build was stopped by the 14 GB disk guard before `repo` linked. Installed generation: 148 ms earlier, 242 ms under load on 2026-12-22; unoptimised tree: 324 ms. Measure again with the next installed generation.
- `fleet status`: every section, `hosts` included, is native; other arguments are refused natively in English and German. `leases`, `capacity` and `backlog` are reader ids, not sections, and are refused as unknown sections. Shared cases: `⌨️command/🧪️tests/🔣️sections.json`.
- Local copy: the text summary gives a reader with a stored reading 60 ms, shows the reading with its age when it misses that, and starts a detached `fleet status --refresh-readings`. Files: `.cache/f/fleet-readings.<language>.json`. `why-not-ready` prints the last answer with its age, then reads again in the same run.
- Assistant rows report the installed version; the sealed listing counts skipped entries in both twins (the TypeScript twin stays).
- Not measured: the 100 ms first output of the two fleet commands (no binary).
- Verified: `cargo check -p semio-framework-repo-cli`; TypeScript tests (fleet-status, why-not-ready, runtime subset, hosts, sealed, tool setup, assistants). Rust test targets of round 2 were never compiled or run here.

## `todo list`: how to measure with the next installed generation

Goals: first call under 8 s, call after more than an hour under 3 s. Installed 25dbcf (without the patch), load 8:
21.1 s first, 0.59 s second. Not measured yet with the patch.

"After more than an hour" means only that the journal position in the index (`feed.at`) is older than 3,600,000 ms; the
listing then skips the journal and compares every stamp. Setting that time back gives the same path without waiting. Run
from the checkout root, with no other `todo list` in between (it would renew the position):

```sh
rm -f .cache/t/todos-*.json .cache/t/todo-stamps-*.json    # cold: the documented rebuild switch, caches only
/usr/bin/time -l repo todo list --json >/dev/null           # first call
/usr/bin/time -l repo todo list --json >/dev/null           # warm call (journal)
python3 -c 'import glob,json; p=glob.glob(".cache/t/todos-*.json")[0]; d=json.load(open(p)); d["feed"]["at"]-=3700000; json.dump(d,open(p,"w"))'
/usr/bin/time -l repo todo list --json >/dev/null           # "after an hour" (stamps)
```

- Three rounds, medians, note the load (`uptime`); `time -l` gives wall time and peak resident memory.
- Check that the stamp pass really ran: `head -c4 .cache/t/todo-stamps-*.json` prints `TST2` after the cold call, and
  `feed.at` is current again after the third call.
- Do the cold call first. A `TST1` table left by an older generation is rejected, so without it the first stamp pass would
  be a full read; an older generation run in between rewrites `TST1` and has the same effect.
- Not covered: the file system cache of the operating system stays warm, which after a real hour it may not be (emptying
  it needs administrator rights). Take one real measurement after an idle hour when there is one.
