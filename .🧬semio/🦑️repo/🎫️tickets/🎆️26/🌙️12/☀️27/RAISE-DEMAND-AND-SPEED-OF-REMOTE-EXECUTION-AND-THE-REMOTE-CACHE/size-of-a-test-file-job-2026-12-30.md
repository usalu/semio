# 📏️ The size of a test-file job, 30 December 2026, 10:22 (replaces the version of 10:10)

Read and measured by remote-cache-exec. No figure, guard or limit was changed. The first version said that no worker peak existed; that was wrong, I had looked in the wrong folder.

## Where the figure comes from

1. The file's own peak from earlier remote runs, times 1.15, at least 512 MB: `🔬️checkout-test/🔌️client/🟦️.ts:98`, `checkoutTestNeedV1` in `📐️policy/🟦️.ts:223`. Store on the hub: `.cache/f/offload-test/.cache/f/gate-peaks-tree`, 1,028 test files, written 22 to 29 December.
2. Else the file's row in the budget table (9 files).
3. Else the class figure, 1,536 MB: `🌡️load/🧮️need/🧬️schema/🔣️.json:14`.

## What test files really hold

| | Count | Median | p95 | Highest |
|---|---|---|---|---|
| Workers, own peak per file | 1,028 | 819 MB | 1,430 | 6,630 |
| Hub, samples per suite (`estimates.json`) | 782 | 336 | 1,279 | 2,474 |

Both count child processes and, on macOS, swapped memory (`phys_footprint` over the process tree). On a worker the job holds more than the test on the hub; the cause is not known (possibly the preparation of the test copy in the same tree).

- 958 of the 1,028 files already ask for less than 1,536 MB. Median request 942 MB.
- 34 of the 1,028 went above 1,536 MB. For a file nobody knows, 1,536 is a sound figure.

## Rules tested backwards, both rejected

| Rule for a file without a peak | Files | Peak above the request | Typical request |
|---|---|---|---|
| highest of its suite on the hub, plus 15 % | 788 | **578** | 715 MB |
| highest worker peak of the other files of its suite, plus 15 % | 839 | 25 | 1,790 MB, more than the class figure |

## What is worth doing

- Leave 1,536 MB for unknown files.
- Record the peak also when a run ends otherwise than with exit 0 or 1, or when the guard stops it, as a lower bound and only upwards. Today nothing is recorded then, so the next request is no higher.
- Name the source of the figure in the log.

## Why g1-m16 and g1-m21 have no room (medians of the 30 minutes to 10:26, `record-grants.py`)

| MB | g1-m16 | g1-m21 |
|---|---|---|
| available memory | 4,697 | 3,690 |
| floor | -2,457 | -2,457 |
| charge for swap | 0 | -319 |
| booked and not used, the eight largest bookings | -1,799 | -896 |
| booked by the others, use not published | up to -1,060 | up to -2,048 |
| **room** | **at least -432** | **at least -2,101** |

The room is a lower bound, because the unlisted bookings are partly in use. The scheduler reported no headroom for both at 10:21. No booking without a living owner was found on any machine (eight largest of each).

- **g1-m16, one booking of ours:** a `command` of 1,792 MB, about half an hour old, never measured. The gate charges it 1,024 MB all that time (`memory.unobserved`: from 5 minutes on, at least 1,024 MB). Its age matches `components describe block` (591 MB), which has a second, measured booking inside it. If that is so, its memory is counted twice: as used, and as still to come. Inferred.
- The same kind, unmeasured for over 2 minutes, mean over the time since 08:08: m06 471 MB, m18 469, m08 310, m16 243, m07 145, m02 85, m15 25.
- **Services:** each is booked at its use plus 128 MB. On m21 that makes about 900 MB for the eight largest bookings. Checked before: a smaller margin would give back about 100 MB.
- **Who holds the memory:** our own sync program with its helpers: 5,673 MB on m16, 5,377 on m21. The person's ChatGPT: 2,084 and 4,545 (theirs, left alone).

## Why the outer booking has no reading (read in the code, 10:35)

- It is on purpose. `🎫️gate/📜️receipt/🦀️.rs`, `check`: when the process tree of a booking contains another booking that is measured (`credited_holders`, `overlaps_credit`), the outer one gets no reading, so the same memory is not credited twice.
- Then `memory.unobserved` applies: from 5 minutes on it is charged at least 1,024 MB as still to come (or its whole size when smaller), for as long as the inner booking lives.
- What is missing: the outer booking's own part, its tree without the inner tree. With that reading it would be charged for what it holds.
- Seen since 08:08, never measured in their whole recorded life: `command` 1,792 MB on m16 (2,163 s) and m06 (2,785 s), `cargo` 1,695 on m18 (1,828 s), `command` 640 on m07 (2,437 s), 1,280 on m15 (256 s), 768 on m18 (761 s). That these are all of this nested kind is inferred; `components describe` on m16 fits.
- **The repair is in Rust, so it needs a native release (the user's hold).** Changing the 1,024 MB instead would change a guard; not proposed.

**Correction, 10:40:** the gate that decides about our jobs on a worker is the TypeScript one. It already takes the resident size of the outer booking's own processes off the charge (`🎫️gate/🫙️resident/🟦️.ts`). So on m16 the outer booking costs about 1,024 - 591 = 433 MB of room, not 1,024, and the room in the table above is about 600 MB too low for that case (591 is a footprint, the gate uses resident memory; so roughly). The native gate has no such step. Specification: `spec-outer-booking-is-read-2026-12-30.md`.
