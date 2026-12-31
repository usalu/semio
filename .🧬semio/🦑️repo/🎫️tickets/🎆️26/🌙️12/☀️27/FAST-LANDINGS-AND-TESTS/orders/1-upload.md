# 📮️ Landing order: `an-upload-opens-its-file-when-it-is-read-stage`

Sum `29bf4c929107a08320dfe65ac7479685909a9a27a4a03b778e820590f634086a`, 2 files. An output is opened when the store reads it: a refused upload leaves no stream that ends the worker later

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" an-upload-opens-its-file-when-it-is-read-stage --write
```

Dry run at 05:48:54: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | an-upload-opens-its-file-when-it-is-read-stage
- Read at 05:48:54, records first, then the machine itself.

## Files in their order

1. changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🟦️.ts`
2. changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" an-upload-opens-its-file-when-it-is-read-back-stage --write --receivers-read="roll-back of an-upload-opens-its-file-when-it-is-read-stage"
```

It puts the 2 changed files back to live's text of 05:48:54; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- Tests: OFFICIAL yes, worker test, 25 of 25 cases (04:41). The new case is red on live's text (04:39).
- would-promote: promotable (04:56), together with a-foreign-owner-stop-first and both land-check stages.
- Not run: other tests that only reach the worker file; a real full store on a machine.
- Exported types (`exports-changed.py`, 05:36): none changes, no new exported name. A distant type error cannot come from this stage.
- Types: CLEAN at 05:48:40, 30 of 30 files (its own, every direct importer, those through a package name) in part 1 of joint check 27; the compiler read 5,670 files, none of live. Log `🗑️generated/types7-joint-types-27-CHECK-ONLY-stage.log`.

## Tests to run on live afterwards

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/👷️worker/🧪️tests/🟦️.ts`
