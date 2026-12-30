# 🧭️ Design of the sync chain: slice 2 and the expiry of delete rows

Owner: sync-ready. State 22 Dec, 23:40. Decisions, not evidence; evidence is in `README.md`.

## Working copy

`X = /private/tmp/claude-501/s/571118119844/scratchpad`. `X/tree` is the only copy; it holds the live tree of 23:16 plus the turn-2 chain, replica-status, replica-idle and healer-pace. `X/stage/<n>` are clones of `🤝️shared-worktree` alone at each step of the chain (0 live, 1 turn 2, 2 replica patches). Everybody edits `X/tree`, by small exact edits, never by writing an old file back.

Tests: `sh X/tools/t.sh <file>…` (own home, temporary folder and git ceiling; scenario tests are refused). No Rust compile before the coordinator gives the slot.

## Slice 2: what goes

One rule replaces all mechanisms: **a path below `.git/` or below `.cache/f/` is machine-local.** It is asked once, in `🚧️boundary`, at every door: outgoing walk, incoming event, snapshot seed, snapshot jump, proof fold, state load. A row that fails it is not kept in memory. This is the boundary of the product, not a reader for an old format, so it stays.

| Removed | Rust | TypeScript |
|---|---|---|
| pack retirement | `🪦️engine-retire` | the retire list of `semio-packs.json`, pack removal |
| loose drain | `🧷️packgate/🪨️loose`, `⚙️engine/🌿️stage` drain | `🪨️loose-drain`, `🧷️packgate/🪨️loose` |
| pack gate, checks in slices | `🧷️packgate` | `🧷️packgate` |
| pack order | class 0, `STRUCTURAL`, `.git` rows of `apply_class` | the same |
| stage and index transport | `🌿️git/📮️stage`, index realm, `heal_git`, `HealSweep` | `indexHost`, `healGitV1`, stage |
| linearise | `🌿️git/🔱️linearize`, `branch_ref` | its twin |
| consolidator | none | `🧱️consolidate` |
| comparison of `HEAD`, stage and view between machines, repair from the fleet | `🩺️attest`, `🌿️git/🪟️view` where nothing else uses it | the same |

What stays: the history gate and merge bases on local refs; `git_broken`, the repair of an unreadable config and the shallow marker (local repairs); the reaper of file system monitors; the sweep of git's own leftovers if it is local.

Taken along because the removal needs it:

1. `🧾️objectsum`: `🎣️tiers` uses its SHA-1. If that is the only user left, the SHA-1 moves to where it is used and the rest goes.
2. The canary file lies in `.git/objects`. It moves to a folder the watcher covers and the boundary keeps local; the probe never relies on it travelling.
3. Joining: a machine needs its own `.git`, made by `git clone`. `join` refuses without a readable repository and says so in English and German, because an unreadable history holds every publication.
4. `status` says how far `HEAD` is behind its upstream, from local refs, without network. No ref or index is ever moved by the daemon.

A test goes with its mechanism only after it was read: where it also covers something generic, that part is kept as a test on a plain file. Every removal is listed with its reason in `removed-tests.md`.

## Expiry of delete rows

### The event
`forget {through, cursors}` in the journal of the machine that issues it. `through` is an hlc time, `cursors` one position per origin.

### Who may issue it, and when
Members are all origins without a retirement record. For each member M:
- `read(M)` is the lowest position in M's journal that any member has attested.
- `floor(M)` is the time before which everything M wrote has been read by everybody: if M's attestation names the end of its own journal and `read(M)` reaches it, the clock of that attestation; otherwise the time of the last event before `read(M)`.

`through` is the smallest `floor(M)`; `cursors` are the `read(M)`. A member without a fresh attestation holds it back, and `status` names it. The time comes from the hlc, which only grows within one origin, so **no member can later write an event at or before `through`**. That is what makes forgetting safe: no put that is older than a forgotten delete can still arrive.

### What a machine does with it
It folds a `forget` when its own cursors have reached `cursors`; until then the event waits. Then every delete row at or before `through` goes, from the manifest and from the register, except where something here still reads it (present on disk, queued, open or stalled set, held round, pending or conflicted entry). Those go later by the same rule. `forgotten`, the highest `through` folded, is kept in the state and in every snapshot. A snapshot drops the same rows.

### A machine that was away
- It still has its journals to read: it replays the deletes, then folds the `forget`. Nothing special.
- Its journals were reclaimed, so it takes a snapshot: a row of its register that the snapshot does not hold, at or before `forgotten`, was deleted by the fleet. Bytes equal to the register row move to `.cache/f/lost`; changed bytes are kept in place, published as new and reported. Nothing goes without a copy.
- It was retired and returns: it takes the snapshot path before it publishes anything.
- A put from an origin that is retired or on probation, without a head and at or before `forgotten`, is held and shown.

### To be proven by cases
current member; lagging member; member that is silent; away with journals; away without; retired and returned; a late put of a lagging member; a restart between event and fold; two issuers at once; a path deleted, forgotten and created again; the live-path digest is the same before and after on every machine.
