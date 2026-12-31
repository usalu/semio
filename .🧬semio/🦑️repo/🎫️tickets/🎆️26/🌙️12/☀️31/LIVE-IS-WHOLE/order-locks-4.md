# 📮️ Landing order: `locks-portion-4-stage`

Sum `83a9b7c86ac92fb2aad481a5654626f609a42abf3a96173dd5c024c13c006d89`, 6 files. Lock files fit their manifests again, portion 4: only entries of our own crates are added

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-4-stage --write
```

Dry run at 06:13:16: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | locks-portion-4-stage
- Read at 06:14:31, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock`
2. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock`
3. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock`
4. changed `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock`
5. changed `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock`
6. changed `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-portion-4-back-stage --write --receivers-read="roll-back of locks-portion-4-stage"
```

It puts the 6 changed files back to live's text of 06:13:16; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What it changes:** 6 workspaces that refuse every build with `--locked` today, same cause as portion 1. Only entries and dependency lists of our own crates are added: 27 crates, 67 changed lists. Outside packages: 0 added, 0 removed, 0 changed in version or checksum (`lock-versions.py`).
- **Cargo's answer for each file** (`cargo metadata --locked --offline`, 31 December, by 05:23): all 6 fit; table below.
- **No sample of its own:** waived by the coordinating session on 31 December. The sample of portion 1 (epw, exit 0, 506 crates) shows that a build runs with such a lock. A lock that were still wrong would refuse as it does today.
- **Not run:** any build in these workspaces. **The cache:** by reading of the unit key a lock is not in it.

| Lock | Lines added | Cargo's answer to the new text |
|---|---|---|
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/Cargo.lock` | 56 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/Cargo.lock` | 91 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/Cargo.lock` | 57 | fits (full proposal) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.lock` | 69 | fits (full proposal) |
| `✏️s/🔌️plugins/🔋️energy/🧩️extensions/🌦️epw/Cargo.lock` | 17 | fits (full proposal) |
| `✏️s/🔌️plugins/🪐️space/🫀️catalog-documents/Cargo.lock` | 18 | fits (full proposal) |

## Tests to run on live afterwards

None named.
