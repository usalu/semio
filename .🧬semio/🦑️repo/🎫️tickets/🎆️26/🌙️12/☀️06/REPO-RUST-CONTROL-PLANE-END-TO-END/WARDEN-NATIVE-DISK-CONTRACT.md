# Warden reclaim evidence and native disk admission contract

## Running reclaim controller

The host Warden's entrypoint imports the TypeScript disk-watermark controller. The native Rust capacity command reads its state and can wait through its publication. The matching Rust code does not own the reclaim scheduling decision.

On December 16 at 05:58 UTC, live PID 4559 published memory-Warden code `cb3f52bc3b67712b` and disk-watermark state version 1. Python independently reproduced the same digest from the 44 authored source files listed by the Warden schema, including the real disk-watermark controller. This identifies the active Warden as already running the absent/empty normalization. The dispatcher publication named the installed Repo launcher. Runs `20261216T055809340Z-67615-bjigc8` and `20261216T055834289Z-68358-hc0wku`.

The live state recorded 657 starts and 446 cumulative futile attempts. Its latest hard host sweep had succeeded and measured 1,067,732,992 bytes of relief. A subsequent hard sweep reported zero entries removed and kept active or recently used scratch directories. Runs `20261216T055802793Z-67427-zuykku` and `20261216T055845033Z-68539-snmadz`.

The 05:58:45 and 06:00:56 fingerprints both contained `test-sandbox:-`, although the empty directory's modification time moved. Scratch changed from four entries to three. The populated Rust temporary area kept 16 entries and changed modification time. These are real changes in the watched areas while the host remained below its hard watermark. The cumulative futile count alone cannot show duplicate retries against an identical collectable inventory. Runs `20261216T055845039Z-68538-123jsk` and `20261216T060056425Z-71529-7ubz2i`.

## Native admission correction

The native disk selector accepted a fresh Warden publication without calling its existing live-contract check. The native wait then used embedded policy values even when the checkout had changed its authored policy, state schema, or Warden directory definition. The mismatch branch was documented and its comparison routine already existed.

A fresh publication now enters the native wait only after that existing compatibility check succeeds. A missing or changed contract routes to the retained command implementation. Missing or stale publications still follow the existing no-controller path. A malformed publication still delegates, and an owned Repo launcher or invocation without a machine store bypasses the controller lookup as before. The Warden's thresholds, fingerprints, and live process lifecycle are untouched.

## Verification

- The eight neutral cases record the decision and the number of publication and contract reads. The exact native selector initially failed because it skipped the contract probe. Run `20261216T055946089Z-69752-63ddq0`.
- After wiring the guard, an exact-source 256 MB rustc probe reproduced all eight vectors using controlled publication and contract ports. Python SQLite independently matched the same outcomes and per-port read counts. Runs `20261216T060034636Z-70818-dwel4z` and `20261216T060034627Z-70819-ixjn3g`.
- The Rust crate suite now includes a physical selection regression against an authored checkout and an empty disposable contract directory. The dedicated contract comparisons still cover a tuned policy and a changed schema. The physical crate regression awaits an ordinary crate test run. The focused probe covered all eight selector cases without taking another Cargo lane.
- The scoped diff check passed. Run `20261216T060056426Z-71530-yj3qxp`.
