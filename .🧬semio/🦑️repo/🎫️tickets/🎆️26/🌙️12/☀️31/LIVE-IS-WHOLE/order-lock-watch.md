# 📮️ Landing order: `lock-watch-code-stage`

Sum `88a654092a68a6a7b56fdb15f4df16424a62b50030169586e1c54f268d15bd63`, 17 files. The lock watcher: reads whether every Cargo.lock fits, names each misfit once and lays the locks Cargo accepts as one stage; nothing starts it yet

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" lock-watch-code-stage --write
```

Dry run at 16:55:29: NOT KNOWN: g1-m14 | 17 of 17 files | not in the list, whose copy is of 30 01:21; OWN TEXTS: 0 on 0 machines, 13 of 15 machines answered, 17 files | machines 55 s, journals and list 0 s | 16:55:29; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | lock-watch-code-stage
- Read at 16:55:48, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🟦️.ts`
2. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🧪️tests/🐍️.py`
3. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🧪️tests/🟦️.test.ts`
4. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔀️lock-correction/🧪️tests/🧫️fixtures/🔣️.json`
5. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/👷️worker/🟦️.ts`
6. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/📖️reading/🟦️.ts`
7. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/📖️texts/🔣️.json`
8. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/📖️texts/🟦️.ts`
9. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🔌️adapters/🟦️.ts`
10. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🔣️.json`
11. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🗂️index/🟦️.ts`
12. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🛰️sidecar/🟦️.ts`
13. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🟦️.ts`
14. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🧪️tests/🟦️.test.ts`
15. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🧪️tests/🧫️fixtures/🔣️.json`
16. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🧬️schema/🔣️.json`
17. new `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🧮️inventory/🟦️.ts`

## Way back

Not needed: only new files.

## Papers

- **What it brings:** 17 new files. `🔀️lock-correction` lets Cargo itself complete a lock, offline, in a folder of links, and never writes to live. `🔒️lock-watch` reads every ten minutes whether live's Cargo locks still fit, names each new misfit once with the manifest and the machine that brought it, and lays the locks Cargo accepts as one stage for landing.
- **Why:** on 31 December about 180 of 194 locks stopped fitting between 07:48 and 09:49, and nobody noticed before 13:30.
- **Effect of the landing:** nothing starts it and no role restarts. After it I run its rounds from a detached loop at the lowest priority (`lock-watch-loop.sh`), until `lock-watch-starts-with-the-server` lands together with a restart that comes anyway.
- **Bounds:** low priority; never two at a time; below 25 GiB of free disk it writes no stage; silent when nothing changed; an outside package that would change is named, never taken.
- **crates.io:** only after the offline try failed, only the index, only names of outside packages, at most once an hour for each. Tested with a canned answer; no real request has been made.
- **Measured over live, dry:** first round 299 workspaces, 450 s, 310 MiB at most, 0 misfits (Cargo's own count at 15:22: 194 of 194 fit); a round with nothing new 1.5 s and 242 MiB. The final text once more at 16:30: 4 s, silent.
- **After a big wave** (185 changed workspaces, an earlier version): 723 s, up to 341 MiB in all processes together.
- **Not run:** Windows and Linux, a real question to crates.io, the start as a role.
- **Way back:** end the loop with the file `🗑️generated/lock-watch-stop` in this ticket, then remove the 17 files.
- **Tested on the sealed line,** 31 December, 16:44, keeper sum 4f2613bc4065e8ff: 40 pass, 0 fail (14 in the correcting module, 26 in the watcher), among them one that starts the real program as a process of its own.
- **Stop in the reach check:** "worktree 12". Twelve of the files lie in the area of the shared worktree, which asks for a deliberate yes. They are new files in two folders of their own; nothing on live imports them, and `contract`, `rust` and `native` are 0.
- **Types:** my worker's check of the final text found nothing in these files; the check of fast-landings is in the queue.

## Tests to run on live afterwards

None named.
