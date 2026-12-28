# 🧺️ The overlay's own `.cache`

## Today

`overlay.mirrors[".cache"] = 3` makes three levels real folders and links every other entry into live
(`landMirrorDirectoriesV1`). Writing, appending or truncating through a file link, and anything through a
folder link, changes live. `🗑️generated/overlay-links.txt` counts them (12 291 run folders, keys, claims, …).

## Stage 1 — `overlay-cache-first-stage` (live + b7)

`.cache/f/identity` and `.cache/f/runs` are not in an overlay.

- Policy `overlay.withheld`: `{path, neededBy, reason{en,de}}`. `neededBy` lists test files; a run that names
  one gets a **clone**, never a link. It is empty today: the tests that use an identity or run records make
  their own in temporary folders.
- A warm or cloned overlay loses the old links at its next binding. Removal refuses to pass through a linked
  folder, so it can never reach live.
- **The trap:** `.cache/f/machine.json` stays linked and names the fleet store. Code that finds a machine but
  no keys (`syncFleetIdentityV1`, called by the remote cache, sidecar agent, scheduler) **makes new keys and
  publishes them over this machine's registration**. So a root carrying `.land-overlay` never makes keys.
- Cost: a remote-cache client rooted in an overlay has no read token and no signer; it works locally.

## Stage 2 — every place declared

Policy `overlay.cache`: a list of `{path, mode: "shared" | "cloned", reason}`; **everything else is left out**.

| mode | meaning | candidates (to be confirmed per reader) |
|---|---|---|
| shared | the whole machine must see one state | capacity and leases, claims, owner claims, the package store `b/d`, `b/t` tools |
| cloned | read at the start, written freely afterwards | `machine.json`, graph and closure state, verdict and fetch-verified caches, baselines |
| left out | default | runs, identity, logs, sidecar leases, phase ledger, lost, quarantine |

- A run that asks for something left out says so on one line, naming the path and the policy file.
- `machinePathV1` preferring the environment's machine state directory is a second way into live and is
  handled elsewhere. The list is about what the overlay *holds*; it sets no variable and assumes none.

### The package store

Generations under `.cache/b/d/m/j` are owner-writable (`-rw-------`), and I found no read-only mode in the
store's code. Proposal, in this order:

1. **Catch:** stamp the generations a binding links (size and mtime) and compare after the gates; a change
   refuses the landing and names the file. Works on every platform, no change to the store.
2. **Prevent:** clear the write bits of files and folders when a generation is sealed; retirement restores
   them first. Stops writes by the same user on macOS and Linux; on Windows only files are protected.

### Law test

For each kind of place (shared, cloned, left out, store): write, append, truncate, rename over, delete and
create beside, from inside an overlay; compare live before and after. A second implementation in Python does
the comparison.

## Stage 2 as built (`overlay-cache-stage`)

- List: `🚉️land/🧺️cache/🔣️.json` (14 shared, 24 cloned, 26 the overlay's own, 95 left out and reported).
  Shared are the `b` partitions and `f/claims`, `f/owner-claims`, `f/provision-leases`.
- Law: every `.cache/(f|b)/<name>` the code names is declared (TypeScript and Python). A name composed
  from a variable is not seen by the law; it is absent from the overlay and reported when resolved
  through `machinePathV1`. A reader that joins the path itself is not reported.
- Cloned: 23 places, 5 861 files, 84 MB, 0.5 s with `clonefile` on whole folders (load 65). Per file it
  was 30 to 50 s. A cloned folder is kept between bindings, a cloned file is copied anew.
- Left out for size: `closure-content` (2.1 GB), `remote-cache-client` (525 MB), `k` (517 MB).
- Store catch: `find -cnewer` over the generations the overlay links, one per generation side by side.
  Measured 21 s for 6 generations (394 000 entries) at load 90; 60 s one after another.
