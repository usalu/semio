# A stopped job finds its lane again

Stage: `/Users/ueli/.local/share/semio/a-stopped-job-finds-its-lane-again-stage`. Written only; no bun test, type check or Cargo run.
Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`; `RO` = `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation`.

## First question: is a takeover safe? Yes, as far as read

- The source is unpacked to one fixed path, `.cache/f/w/0/t` (`RO/🧳️carried-source/🧬️schema/🔣️.json` `policy.lane`; `RO/👷️worker/🟦️.ts` passes it to `receiveCarriedSourceV1`).
- Unchanged files keep inode and mtime (`RO/🧳️carried-source/📥️receive/🟦️.ts:45-66`, recorded identity in `state.json`).
- Cargo runs with `checksum-freshness = true` (`.cargo/config.toml:18`). The kept lane is only taken for the same manifest digest, so contents are equal.

## What was not possible as asked, and how it is done

There is no way to name a lane to the native session, and it removes a `--fresh-lane` lane itself at release (`🏗️build/⌨️command/🦀️cargo/🛤️session/🦀️.rs:347-351`). No native change is made; two existing rules are used:

1. The restart hold (`holdUntilMs`) keeps a lane from every removal, the native one included (`🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs:731-738`).
2. Without `--fresh-lane` the pool first takes the newest free lane of the same workspace and packages, held ones included (`…/🛤️lanes/🦀️.rs:576-578`). The flag is left out only after the worker checked that this lane is the kept one.

## What it does

- Stopped means: cancel, time limit, stalled-growth stop, exit 130/137/143, or a signal. Green and red end as before.
- The last lane the job named is held for 30 minutes if at least 16 GiB are free (`images.soft.bytes` 12 GiB of the disk watermark + 4 GiB margin). One record per Mac: `carried-kept.json` in the unit cache root. One log line in English and German: lane, MiB, until when.
- The next carried job with the same digest, workspace, action, profile, packages, target, lib, tests, suites takes it over. Any other carried job removes it first.
- A sweep in the worker (at start and every minute) removes it when the time is over or the disk is short. It uses `removeIdleLaneV1` with the same proof (mark and taker) as the live code.

## Landing

No changed file imports a new file (only the new test imports its new case file). But new names cross existing files: land the lane `🧬️schema/🔣️.json` first, then the lane `🟦️.ts`, then the worker (it imports the new `sweepKeptCarriedLanesV1`).

## What could go wrong

- **Race:** if someone else on that Mac takes the kept lane between the check and the native pool's choice (same workspace and packages, seconds), the pool may give the job another existing lane that is not fresh. The job does not remove that lane. Closing this needs a native `--lane=<id>` option.
- **Memory guard that ends only a compiler, not the job's session:** the session removes its lane itself before the worker learns of it. Nothing is kept (as today). The worker's own stalled-growth stop is covered.
- A person's build of the same packages on that Mac may take the held lane; it then counts as changed and is left to the pool.
- `trimWorkerLanesV1` (`🧹️idle-trim`) has no production caller that I found, so the time limit rests on the new sweep. If the build agent is not running, the lane stays until it starts; after 30 minutes the hold has lapsed and the ordinary pool may shed it.
- "12 GiB to start a build": I took the image watermark `soft.bytes`; please confirm that this is the limit meant.
- Tests that build the worker's operations on a real checkout also start the sweep.

## Run

- New Python model on a mirror of stage plus the watermark file: `ok`.
- Parse check of the three TypeScript files: all parse. JSON files load. Bases equal the live files. Longest path 225 bytes (repo-relative).

## Not run

New bun test (`RO/🧳️carried-source/🧵️lane/🧪️tests/🧷️kept/🟦️.test.ts`), the existing lane and worker tests, type check, Cargo, any Mac. Not proven: that the native pool really picks the kept lane and that Cargo finds it fresh.
