# 📮️ Landing order: `locks-shorter-stage`

Sum `19ccf83371c0daf84b554068894a0aecf1bbfd5e3b4c5dc7e810000b8b84bf72`, 4 files. Four lock files fit again in which crates of ours fall out: shooting bridge, bim bridge, norm bridge, jack

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-shorter-stage --write
```

Dry run at 06:14:36: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | locks-shorter-stage
- Read at 06:15:42, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.lock`
2. changed `✏️s/🔌️plugins/🏙️bim/🏭️bridge/Cargo.lock`
3. changed `✏️s/🔌️plugins/📕️norm/🏭️bridge/Cargo.lock`
4. changed `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" locks-shorter-back-stage --write --receivers-read="roll-back of locks-shorter-stage"
```

It puts the 4 changed files back to live's text of 06:14:36; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What it changes:** four locks that refuse every `--locked` build today. In contrast to the portions, crates of our own fall out of them: 183 removed, 160 added (almost all in the norm bridge). Outside packages: 0 added, 0 removed, 0 changed (`lock-versions.py`).
- **Cargo's answer** (`cargo metadata --locked --offline`, 31 December, by 05:23): all four fit.
- **Why crates fall out** (`unjudged-locks-2026-12-31.md`, section 4; partly inferred, the journals keep versions, not differences):
  - shooting bridge, 7 crates of the zip family: the stdio png artifact no longer depends on `semio-s-artifact-stdio-zip`.
  - bim bridge, 1 crate (`semio-framework-value-testing-effect-bank`): nothing in this lock uses it any more; the crates found that name it do so for tests, which does not count here.
  - norm bridge, 174 crates: the norm crates name `semio-s-plugin-norm-app-surface` only for their tests, so everything behind it falls out.
  - jack, 1 crate (`semio-framework-graph-engine`): `semio-os-infinite-directed-presentation` no longer names it.
- **Not run:** any build in these four workspaces.

## Tests to run on live afterwards

None named.
