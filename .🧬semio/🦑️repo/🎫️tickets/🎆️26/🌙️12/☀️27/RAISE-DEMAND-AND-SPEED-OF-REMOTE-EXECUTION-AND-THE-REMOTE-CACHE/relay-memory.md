# 🛰️ Why the relay needs so much memory (29 December, 06:55)

- **Measured** (`footprint`, pid 87986, running for two hours): 181 MB now, peak 2,187 MB. The guard ended an earlier run at 1,225 MB (02:34:04). So it is a spike, not a steady need.
- **Read** in `🔁️replica/🛰️relay/🟦️.ts`:
  - `relaySnapshot` streams the newest snapshot of an origin (about 365 MB each) and keeps every checksum named in it, for each origin of its own.
  - `relayOnceV1` does that for up to 8 origins at once, and `relayV1` for all peers at once: up to 16 snapshots at a time.
  - It does so only when the own store lacks the snapshot: after a start, and after the nightly snapshots.
  - `relayOnceV1` also takes the missing part of a segment as one buffer, turns it into one text and splits it into lines.
- **Inferred, not measured:** the snapshots at once are the spike.

## Advice

1. One snapshot at a time for the whole process; look for each checksum as it comes (a small window of copies) instead of collecting all of them.
2. Read segments in pieces, line by line.
3. Then measure the peak again after a start.
4. Only then an entry in the memory guard: booked with what is measured. An entry of 2.2 GB today would take that memory from everybody all day for a need of minutes.
