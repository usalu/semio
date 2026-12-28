# Why the file sync holds 2.4 to 3.7 GB on every machine

28 December 2026, 02:20. Measured with `vmmap` and `heap` on the running daemon of the hub and on a scratch copy of its state file.

**Do not repeat the first part.** These tools freeze the process; the watchdog took that for a hang and restarted the daemon at 02:17:16. Scheduler and cache server went down with it and were back at 02:20:25 and 02:21:06, so the hub was without them for about four minutes. Rule since then: no such tool on a running service (`heap`, `vmmap`, `sample`, `leaks`, `lldb`, `spindump`, `dtrace`); measure on copies or a test program.

## Measured

| What | Value |
|---|---|
| Memory of the daemon on the hub after 14 hours | 2.2 GB, peak 3.6 GB |
| Live pieces of memory | 13.4 million, together 2.1 GB, 164 bytes on average |
| Rows of the register (`state.ckp`) | **1,397,857** |
| of these deleted files | **877,481 (63 %)** |
| files present | 412,327 |
| links | 108,040 |
| The same register packed on disk | **264 MB**: paths 133, checksums 43, times and numbers 88 |

So about 9.6 pieces and 1.6 KB per row in memory, against 0.2 KB on disk.

## Why (by reading `⚙️engine/🦀️.rs`, `🧱️engine-base/🦀️.rs`, `📒️journal/🧾️event/🦀️.rs`)

Each row is kept **twice, as text**: in `files: BTreeMap<String, Known>` and in `manifest: HashMap<String, Entry>`. Both hold the whole path (102 characters on average), the clock text (`hlc`) and the checksum as 64 characters instead of 32 bytes, each a piece of memory of its own. Two copies of these, with the overhead of the maps, give the measured size.

A packed form exists already: `📇️book/📖️path/🦀️.rs` (`Book`: paths in pages of 1 MB, starts, lengths, hashes), used for the checkpoint. The engine does not work on it.

## Proposal, by effect

1. **One store for both, by number instead of text.** The engine keeps the `Book` in memory (paths once, found by hash) and columns like the checkpoint's: checksum 32 bytes, clock as time, counter and origin number. `files` and `manifest` become views on the row number; where both say the same, one bit is enough. Expected: about 264 MB for all rows, plus an index of 10 to 20 MB. **Below 500 MB without giving anything up.**
2. **Deleted files:** 877,481 rows. They are needed so that an old put does not bring a file back. They could stay on disk (looked up by hash only when a put for such a path arrives) or go after a time in which every machine has seen them. Saves about 60 % again; needs a rule by change-sets, because a mistake here brings deleted files back.
3. The peak of 3.6 GB: probably reading and writing the whole checkpoint (two copies of 286 MB) and the fold after a start; to be measured on a test binary.

**Smaller step, if 1 is too large for binary 1:** checksums as `[u8; 32]` and the clock as three numbers in `Entry`, and paths as shared pieces (`Arc<str>`) between the two maps. That removes about 7 of 9.6 pieces per row and by my estimate more than half of the memory, without touching the logic.

## Not checked

- The size of each table by itself. See the next section for the estimates.
- `held-stale.jsonl` (77 MB, 197,209 rows): whether it is read into memory as a whole.
- The effect on speed. Fewer pieces should make it faster, not slower.
- Nothing is proven by a test yet. Next: a test binary that opens a copy of this register and prints the memory per part, before and after.

## Four more tables with whole texts (found by change-sets, by reading; sizes are its estimates)

| Table | Holds | Estimate |
|---|---|---|
| `verdicts` (`⚙️engine/🧾️proof`) | one yes/no per manifest row, key is the path | 0.15 to 0.2 GB |
| `ManifestDigest.terms` (`🏃️daemon/🩺️report`) | path, clock, 32 bytes per live file | 0.1 GB |
| `twin_index` (`🛬️engine-follow`) | folded path and path per live row, after the first question about a twin | 0.1 GB |
| `shas_cache` (`⚙️engine`) | the checksum of every content any journal names (560,545) | 0.07 GB |

So packing `files` and `manifest` alone does not reach 500 MB: all six tables have to use the path numbers, and the save must stop copying all rows (`⚙️engine/💽️persist/🦀️.rs:21`, at most every 60 s, estimated 0.5 to 0.8 GB for that time; this probably explains the peak). About 150 places use the two maps, so change-sets does not expect it proven in time for binary 1.

Split: lean-builds measures, change-sets writes it as a stage of its own.

## Decided 02:35 (change-sets, which writes the engine)

- The large way: path numbers and columns for all tables. First step without a change of behaviour: one interface in front of `files` and `manifest`. The small way is dropped, it would change the same 150 places twice.
- Not in binary 1 unless proven in time; not expected.
- Deleted files stay in memory for now: about 180 bytes each in columns, about 160 MB for all. Whether they may leave memory is a question for the main session.
- lean-builds writes the test program: memory per part over a scratch copy, `Replica::open(settings)`, settings as in `settings_of` (`⚙️engine/🧪️tests/🦀️.rs`), `state.ckp` in `.cache/f/` below a scratch worktree, an EMPTY scratch store. Never the real store: opening can write there. It has to exist before the tables change, so that the old text is measured too.

## The size over time, all machines (03:15, from the published records of the memory guards, 02:22 to 03:15, a value every 5 to 15 s)

Middle over 16 machines: lowest 2.2 GB, usual 2.8 GB, highest 3.7 GB (g1-m10: 2.2 to 4.8).

- **It jumps by 1 to 1.5 GB and comes back** after one to two minutes, again and again: g1-m07 2.63 -> 3.77 -> 2.62, g1-m20 1.74 -> 2.89 -> 1.74, g1-m21, hub 1.6 -> 2.8. So it is a working peak, not a leak. A save fits (change-sets estimated 0.5 to 0.8 GB for it, so it would be larger than thought); a fold after incoming changes is the other candidate. Which of them it is these records cannot say; the test program can.
- **The resting size does not grow with age:** g1-m20 (22 h) 1.7 GB, g1-m06 (2 h) 1.6, g1-m22 (89 h) 2.6.
- For a 16 GB Mac both count: about 2 GB always, about 3.5 GB several times per ten minutes.

## The jump is very likely the save (change-sets, by reading, 03:20)

A save holds three whole copies at once: all rows of `files` as text (`⚙️engine/💽️persist/🦀️.rs:21-24`), the compact tables built from them (`💽️engine-persist/🦀️.rs:102`), and the same tables once more as bytes for the file (`📇️book/📥️load/🦀️.rs:181`). Estimated 1 to 1.2 GB together; measured 1 to 1.5.

- **First repair, `save-lean-stage` (change-sets writes it):** each copy is given up as soon as the next is built. Three source files, the written file stays the same byte for byte. Expected: jump of 0.4 to 0.5 GB. Then the tables, as decided above.
- Also copies whole tables: the file scan (`🏃️daemon/📡️tiers/🦀️.rs:173`), all paths as text while it runs, about 0.17 GB.
- Needs a new native program, so it helps from binary 1 on, not earlier.
