# 📮️ Landing order: `hub-lists-no-moved-apps-stage`

Sum `29ce2394f308da3b467dca7dde86c459a825c59b4e91c2125194b222a63f3f14`, 2 files. The hub workspace loads again: the four Eurocode apps that moved to eurocode-ground on 29 December are no longer listed at their old place

## Command, from the root of the checkout

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" hub-lists-no-moved-apps-stage --write
```

Dry run at 13:39:26: 0 importer(s) would break; RECEIVERS: nothing new is asked for by a changed file; dry run, nothing written.

## Receiving machines, g1-m03 among them

- RECEIVERS: nothing new is asked for by a changed file
- Readiness: tools stays | hub-lists-no-moved-apps-stage
- Read at 13:39:58, records first, then the machine itself.

## Roles that restart on every machine (`restarts-roles.ts`)

- no role restarts

## Files in their order

1. changed `🌎️hub/Cargo.toml`
2. changed `🌎️hub/Cargo.lock`

## Way back

```bash
python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/apply-stage.py" hub-lists-no-moved-apps-back-stage --write --receivers-read="roll-back of hub-lists-no-moved-apps-stage"
```

It puts the 2 changed files back to live's text of 13:39:26; new files stay and nobody loads them then. It fits only once the stage is live.

## Papers

- **What is broken on live since 31 December, 09:22:17:** `🌎️hub/Cargo.toml` lists four members that do not exist (Eurocode apps en1997 and en1998, editor and viewer, below `📗️eurocode`). Cargo refuses to load the workspace ("failed to load manifest for workspace member"), so **no crate of the hub workspace can be checked or built**, components of play among them.
- **How it came about (read):** the four apps moved to `⛰️eurocode-ground` on 29 December; the old folders are gone and the new ones are listed. g1-m01 sent an older member list with a set of 154 files. The same set brought real news in the lock (`semio-os-channel-presence` and others), which stays.
- **The mend:** the manifest is byte for byte the version before that set (f2855a86, 30 December, 08:01). The two differ only in these four lines and the place of one line (acoustic). In the lock only the four dead entries go; nothing listed them.
- **Cargo's answer:** `cargo metadata --locked --offline`, 31 December, 13:40, over a folder of links to live with these two files (`judge-stage.py`): the hub fits. Live as it is: "failed to load manifest". `✏️s` fits in both.
- **Not run:** a compile. The author's own copy on g1-m01 may still hold the four lines and send them again.

## Tests to run on live afterwards

None named.
