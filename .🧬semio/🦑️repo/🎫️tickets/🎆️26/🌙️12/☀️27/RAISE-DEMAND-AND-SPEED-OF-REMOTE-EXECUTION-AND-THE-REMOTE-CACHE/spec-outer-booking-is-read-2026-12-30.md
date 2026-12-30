# 🪆️ Specification for the next native release: an outer booking is read without its inner one

By remote-cache-exec, 30 December 2026. Not written, not tested. Decided by the main session: no Rust now.

## Today

- Place: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs`, function `check`; helpers `credited_holders` in `🎫️gate/📎️attachments/ownership.rs` and `overlaps_credit` in `🎫️gate/📎️attachments/🦀️.rs`.
- When the process tree of a booking contains another booking with a reading, the outer one gets no reading (`observedMegabytes` null). From 5 minutes on, `memory.unobserved` charges it at least 1,024 MB (or its whole size when smaller), as long as the inner one lives.
- **The TypeScript gate already helps itself:** `🎫️gate/🫙️resident/🟦️.ts` (`withResidentGrantTreesV1`) gives a booking without a reading the resident size of its own tree, without the processes at the head of other bookings and what lies below them. That part is taken off the charge. It counts resident memory, not swapped memory.

## Rule

1. Outer booking: reading = footprint of its own tree without the trees of inner bookings that have a reading.
2. An inner booking without a reading stays part of the outer one.
3. Nothing else changes: floor, `memory.unobserved`, the charge of a new booking.

## Test cases

| Case | Expected |
|---|---|
| outer with one measured inner booking | outer = its own part, inner = its reading, the sum counts each process once |
| outer alone | as today |
| inner booking ends while the outer runs | the next reading of the outer covers what is left |
| two inner bookings, one inside the other | each process once |
| new booking, not read yet | charged in full, as today |
| reading fails or is incomplete | today's charge, never zero |
| inner booking of another boot or with a reused process number | not taken off |

The TypeScript twin and an independent reader should give the same numbers for the same process table.

## Seen since 08:08 on 30 December, without a reading in their whole recorded life

| Machine | Booking | MB | Last age seen |
|---|---|---|---|
| g1-m16 | command | 1,792 | 2,163 s |
| g1-m06 | command | 1,792 | 2,785 s |
| g1-m18 | cargo | 1,695 | 1,828 s |
| g1-m18 | command | 768 | 761 s |
| g1-m15 | command | 1,280 | 256 s |
| g1-m07 | command | 640 | 2,437 s |

That they are nested is inferred. On m16 it fits by age: `components describe block` with 591 MB of its own and a second, measured booking inside.
