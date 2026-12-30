# 🗜️ Design: the cache stores compiled files compressed (29 December, 06:30; nothing built)

## Decision proposed

Way **C**: APFS compresses the file, every reader still sees the plain bytes. The cache writes an uploaded blob compressed at once.

## Measured on 20 real libraries (823 MB, 1 to 210 MB; hub load 50 to 60)

| | Size on disk | Compress, per CPU second | Read, cold, per CPU second |
|---|---|---|---|
| plain | 100 % | | 6,396 MB |
| zstd level 1 (other sample) | 8 to 14 % | not measured per CPU second | every reader would need a change |
| APFS, LZVN | 12.0 % | 81 to 103 MB | 2,464 MB |
| **APFS, LZFSE** | **10.1 %** | **138 to 164 MB** | 1,712 MB |

- **Written at once:** 823 MB of content cost 83 MB of writes (LZFSE), 98 MB (LZVN). No plain copy touches the disk.
- **Correct:** all 40 files read back with the same checksum and the same size in `stat`.
- **Reading by the clock**, cold: `read` 1,245 to 1,716 MB/s against 921 to 3,832 plain; `mmap` 252 to 697 against 199 to 317. No clear loss; the spread is large at this load. Measured with files from `ditto` (LZVN).
- **Cheap copy:** `cp -c` of a 210 MB file took 27 ms and stays compressed (25 MB). A hard link too.
- **Writing into a copy:** one byte makes that copy plain (218 MB, 513 ms). The source stays compressed and intact.
- `ditto --hfsCompression` alone compresses nothing: it makes a cheap copy. It needs `--noclone`, and it needs the plain file first, so it saves space but no writes.

## How it is written

1. Split into pieces of 64 KB; compress each with LZFSE (`libcompression`, a public system library); a piece that does not shrink is stored plain with a mark.
2. Write the table of positions and the pieces into the resource fork (`<file>/..namedfork/rsrc`), an ordinary file write.
3. Set the attribute `com.apple.decmpfs` (type 12 and the plain size), then the flag `UF_COMPRESSED`.
4. Read back, compare size and checksum, then rename into place. A mismatch: write plain.

TypeScript can do it through `bun:ffi` (`libSystem`, `libcompression`). No new native program.

## Where

- One interface: `store blob (stream, size, digest) -> plain | compressed`. macOS on APFS uses this; every other system, another file system or any error writes plain. The answer says which.
- One place: the new write module of `cas-writes-every-byte-stage`. Only uploads that arrive over the network go through it.
- **Not** for blobs taken in by a cheap copy from a build folder: they cost nothing now, compressing them would add writes.
- Only from 64 KB upwards and only if the first piece shrinks to 80 % or less.
- Compression runs in worker threads, not in the cache's own loop. At 20 MB/s of uploads it needs about 0.15 core.

## What has to change with it

- **Bookkeeping counts logical bytes today** (`.size`: 46 places in the cache's store, 20 in the collector). Limit, marks, "freed" and `cas status` have to count blocks (`blocks × 512`). The native reader of `cas status` too; that one part needs the native program and may follow later, if it says which bytes it shows.
- Checks that compare `size` with the expected content size stay right: `stat` shows the plain size.

## Risks

- Apple documents the tool (`ditto`) and the compression library, not the layout in the resource fork. Other tools rely on it. Step 4 and the plain way back cover a change.
- A file above 4 GB does not fit the table (32-bit positions): store it plain.
- Copies to another volume (disk images) become plain there; nothing gets worse than today.
- Not tested: a crash between step 2 and 3, macOS versions of all workers, thousands of small files, Time Machine, the replica (it does not carry the store).

## Way A (compressed on the wire)

Independent of C and only for the network. The network has not been a measured limit so far, so it waits.

## Order of work

1. Interface and writer with tests (language-neutral cases, `ditto` and `cmp` as independent check, damaged and cut files).
2. Bookkeeping in blocks, with a store that holds plain and compressed files side by side.
3. Hub only, behind a switch, one hour measured: writes of the cache per second, CPU of the cache, slow phases of the disk.
4. Then the workers.

# Addition, 06:45: approved to be built, and what came to light

The main session approved building it (switch, hub first, landing not before 30 December). Its six conditions are steps below.

## A packed form exists already, switched off

- The store knows packed objects (`<digest>.z`, DEFLATE; `🗄️cas/🗜️packed`). The cache asks for it at every upload (`pack:true`), and most readers understand it.
- It is off because the installed native program does not declare that it reads it (`casReaderReadsPackedV1()` answered `false` today). About 16 of 80,000 objects have the form.
- **It switches itself on as soon as a native program with that declaration is approved.** It would save space, but the store writes the plain file first and the packed one after it: about 110 % of today's writes instead of 10 %. A cheap copy out of the store would become an unpacking.
- So way C has to REPLACE this path where the file system can do it. Until then, whoever approves a native program should know this.

## Proven from Bun on macOS 27.3.1

- Written by Bun itself through `bun:ffi` (`apfs-from-bun.ts`): 128 MB library to 9 %, 0.72 CPU seconds (178 MB per CPU second).
- A small program, a library it loads with `dlopen`, and the Bun program (62 MB, to 44 %) run out of compressed files. `codesign --verify --strict` accepts all three. A cheap copy of the compressed Bun runs.

## Steps, each a landing of its own

1. **Old output pieces leave** (`ended-output-leaves-stage`, in work). Must be live before the store holds more.
2. **An upload whose blob is there is not written.** Today the whole content goes into a temporary file first and is thrown away after the checksum (`🗃️store/🟦️.ts`, `ingest`). New: if the expected digest is known and a whole blob of that size is there, the stream is only hashed. By bytes this was 6 % of the uploads.
3. **Bookkeeping in blocks**, switch off: logical bytes and blocks both counted and shown; limit and clean-up by blocks. On today's store blocks are 0.7 % above logical bytes (29.2 against 29.0 GiB), so nearly nothing changes. The cache's own limit on referenced content must follow the same measure, else it drops entries five times too early.
4. **Writing compressed**, behind a switch, hub only:
   - under a temporary name, read back and checked, then renamed; a test stops the process at every step and finds nothing half under the real name;
   - another file system, Linux, Windows or any error: plain, with one line that says so;
   - replaces `pack:true` where it works.
5. **Measure** one hour: writes of the cache, CPU, slow phases. Before the store fills: cost of index, ledger and snapshot with more entries. The limit in blocks stays as it is.

## Correction, 07:00: how near the trap was

change-sets looked for whoever writes the declaration `store-formats.json`: nobody does, neither on live nor in the native candidate now waiting for the user. So approving that candidate would not have switched the packed form on. Only a later `repo` build that adds the declaration would have. `packed-way-leaves-stage` removes the path all the same.

## State of step 4

The writer exists as a module of its own (`store-writes-compressed-stage`, `🗃️store/🗜️compressed`), 8 of 8 tests, not yet used by the store. The zlib variant of the file form was tried because Bun compresses it in the background by itself; macOS 27.3.1 refused to open my files of that form, so LZFSE stays.

## Do the Rust readers have to land before the switch? (29 December, 11:26)

No. Read in the source of today; the installed native program is of 22 December, its own source was not compared.

| Rust part | What it takes from the store | Decides by a file's size? |
|---|---|---|
| `cas-reclaim` (called by `unit-hashes/retire`, in every native clean-up) | which objects nobody needs: pins, leases, holders, links, age | No. The size is only added up for the report. |
| `unit-hashes/prune` | whether an object exists | No |
| `unit-hashes` collect, `gc-once` | free bytes of the volume before and after each step | No. It asks the volume. |
| `host-capacity/disk` | total and free bytes of the volume | No |
| `cas-status` | totals that the TypeScript side wrote (`usage.json`, census, history) | No. It shows them; it never measures the objects itself. |

- `repo cache cas status` on the hub runs the TypeScript text today (seen: it loads the build implementation). The native reader steps aside as long as its built-in rules differ from the checkout's.
- What the Rust half adds: the second figure (content next to space taken) in the native status, and a report of freed bytes in blocks instead of content.
- One wrong figure until then: the native clean-up's report says more bytes freed than the disk got back, by the factor of the compression.

## Memory and time on the loaded hub (30 December, 07:00 to 07:10; `compressed-memory.ts`)

80 MB of real blobs from the hub's store, load 65 to 70. "Extra" is the peak above the process before the first write. One run each unless a range is given.

| Setting (batch pieces, batches in flight, workers) | 8 uploads at once | 32 at once | about 60 at once |
|---|---|---|---|
| 16, 4, 2 (as staged) | 97 to 161 MB | 231 MB | not run |
| 16, 4, 1 | 75 to 166 MB | 188 MB | not run |
| **4, 2, 1 (proposed)** | 51 MB | 125 MB | 83 MB |
| 2, 2, 1 | 45 MB | 157 MB | not run |
| plain, 4 at once | 2 MB | | |

- **CPU:** 48 to 59 MB per CPU second with checksum and reading back. The 106 MB (06:45) was the encoder alone.
- **By the clock:** 10 to 47 MB/s against 117 plain (one run). The encoder alone got 11 MB/s of clock time while using 99 MB per CPU second: the processor is crowded.
- A first measurement was taken for a hang; it was this slowness and a limit of 50 s that was too short.
