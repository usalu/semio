# 📮️ Landing order: `document-names-its-head-crate-stage`

Sum `18fc3b8b7a60d384844e3a3f57420b0c4b6ba46a9c61ee30373f087724673b24`, 1 files. The plugin's document crate declares the saved-history head crate its code uses since 10:00

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" document-names-its-head-crate-stage --write
```

Dry run at 14:14:34: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | document-names-its-head-crate-stage
- Read at 14:15:44, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📦️packages/🦀️rust/Cargo.toml`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" document-names-its-head-crate-back-stage --write --receivers-read="roll-back of document-names-its-head-crate-stage"
```

It puts the 1 changed files back to live's text of 14:14:34; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What is broken on live since 31 December, 10:00:** g1-m01 sent new code of the plugin's document crate (`semio-plugin-document-media`). It uses `semio_os_history_head_receiving` in two files, and the crate's manifest does not declare that crate. The crate lies under every plugin, so by reading nothing that uses the plugin SDK compiles.
- **How it came about (read):** the set of 10:00:33 holds 53 files, this manifest is not among them. The locks of the root and of `✏️s` already list the dependency for this crate, so the author's manifest had it.
- **The mend:** one line, the path dependency on `📡️spr/📜️history/📇️head-receiving`, whose manifest has been on live since 09:47:55 from the same machine.
- **Effect on locks:** the root lock and that of `✏️s` fit after it. The other locks need this edge too and refuse until they are renewed; nearly all of them refuse already. `relock.py` runs once more directly after this landing.
- **Not run:** a compile. Carried jobs wait for the hub's disk. The reading rests on Rust's rule that an undeclared crate cannot be named.

## Tests to run on live afterwards

None named.
