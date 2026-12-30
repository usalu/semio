# ⚖️ Units travel with a real size (design, 28 December, 20:58; no code yet)

**Why.** 52 of 77 units that found no machine in ten minutes carried 3,072 MB, the value for "size not known"; 163 of about 1,300 units do. g1-m17 sends 115 of them, g1-m02 25 (`unit-sizes-unknown.md`).

**Measured on the hub** (`peak-spread.py`, one unit cache, 570 peaks of 449 crates): 566 below 512 MB, 2 at 512 to 1,024, 2 above 2 GB. 121 crates were measured under several profiles: largest to smallest 1.7 at the median, 19 at the 90th percentile, 49 at most; no crate has a small value beside one above 2,458 MB. A small sample from one machine; large crates may be missing because they failed or ran elsewhere.

**So:** no factor makes the value of another profile safe, a fixed floor does. The default itself stays at 3,072.

1. **Other profile: DROPPED, 21:15.** The contract of `⚖️travel-peak` says on purpose that a small measurement of another profile never lowers the default: the files carry no kind, a small value can come from a mere check run. The sample above does not refute that: it holds two crates above 2 GB, and exactly those matter. The default and this rule stay.
2. **Shared sizes (the larger half).** Every machine learns alone; a peak comes back only to the machine that asked. The entry of a unit in the shared cache belongs to a slot (crate, target, profile), and a miss already asks for the newest keys of the slot to explain itself. If the entry carries the measured peak, a machine that misses learns the size of the previous version of the same crate and profile without a request of its own.
   - Written by whoever compiled: locally from the measurement of the compiler, remotely from the result of the worker.
   - Read as `measured-shared`, after the machine's own measurement, before another profile; with the usual margin; never for a unit without the same profile.
   - A unit ended for memory writes a lower bound, as today; a lower bound never replaces a measurement downwards.
   - To check first: whether the slot answer returns metadata or only keys, what an older server does with an extra field, and that the field is not part of the unit key.
3. Measure: share of units at 3,072 MB and queue timeouts, one hour before and after.

## Checked 21:15 (read)

- The slot answer (`GET /<instance>/v1/slots/<slot>`, `SlotKeys`) carries keys and times only, closed schema. No change there.
- On a miss `explainFleetMissV1` (`🛰️fleet/🟦️.ts:67`) already reads the manifests of up to four stored units of the same slot. **So the peak belongs into the manifest of the unit** (`parseRemoteUnitV1`), and the reading costs no new endpoint and no change of the server.
- That explanation runs beside the compile today. For a unit without any size of its own the offload would have to wait for it: up to one slot request, four results and four manifests; bound it (for example 2 s) and only when the size is unknown.
- Open: whether an older client refuses a manifest with an extra field (`parseRemoteUnitV1`), and that the manifest is no part of what two machines compare as "the same output" (else a peak would make results differ).

## Settled 22:05 (read in the code, no test yet)

- **An extra field in the manifest breaks no older client.** `parseRemoteUnitV1` checks the fields it knows and ignores others.
- **A size does not make two results differ.** The fingerprint of a unit leaves the manifest out, because it already carries build times (`🌐️remote-cache/🧾️provenance`).
- The part of the entry that decides the key is untouched: the manifest is written after the key.

## Order of work

It touches `🛰️fleet/🟦️.ts`, `⚙️core.ts`, `📜️core.ts` and `📜️script.ts`, which `slow-answer-rebased-stage` changes too. So it is built on top of that stage, after its landing.

1. `prepareFleetV1` puts the name of the unit's peak file into the upload job (it has the arguments, the uploader has not).
2. The uploader adds `peak` to the manifest: megabytes, whether it is a sum of all processes, whether it is a lower bound. Nothing when no measurement exists. A default or a prediction is never written.
3. On a miss without any size of its own, the offload waits at most 2 s for the manifests of the slot and takes the largest stated peak of the same slot, with the rules of an own measurement (margin, linked units, lower bound).
4. Without an answer in time: 3,072 MB as today.
5. Tests: vectors with a Python oracle for the choice; a manifest with and without the field; an older reader.
