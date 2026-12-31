# 📮️ Landing order: `sandbox-step-1-schema-stage`

Sum `22261e6e566d44c702e690a34805e76c4211532c5e0325e3a0b9627105a2f885`, 1 files. A worker without its sandbox takes no units, first step: the new table, which nobody loads yet

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" sandbox-step-1-schema-stage --write
```

Dry run at 06:14:59: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | sandbox-step-1-schema-stage
- Read at 06:16:19, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🔒️sandbox/🧬️schema/🔣️.json`

## Way back

Not needed: only new files.

## Papers

- One new JSON file; no program on live names it (`landing-steps.py`: step 1 of 3). So there is nothing to type-check and nothing promoted loads it.
- Its content was tested in the whole stage: probe 17 of 17, worker 25 of 25, restart 5 (remote-exec).
- Way back: remove the file by hand; while the second step is not live, nobody notices it.

## Tests to run on live afterwards

None named.
