# A save on an old text, minutes after a landing

28 December 2026. Read in the code (live and `held-base-stage`); nothing here is measured.
Case: the hub landed at 05:20:29, g1-m07 sent the same files at 05:22:56 on the text from before. The hub took them; part of the landing was gone until 05:27.

## 1. Is the 15-minute rule in the code, and why?

Yes: `StaleWriterPolicy.graceSeconds` = 900 in `🎣️tiers/🧬️schema/🔣️.json`, judged in `hold_stale_puts` of `⚙️engine/🦀️.rs`.
A put is held only when its base is an older content of the path AND the head is at least 15 minutes older than the put.

The harmless case it protects: two people save at nearly the same time. The second one cannot have seen the first one's text yet. Without the grace, every such edit would be held, even one that takes nothing away.

The gap: within the grace nobody looks at what the put removes. g1-m07's put came after 2.5 minutes, so it passed.

## 2. No grace when the head comes from a landing?

The aim is right, the source of knowledge is not. Every machine judges a put by itself, and all must reach the same verdict (the schema says so). `.cache/f/landed-recent.json` exists on the hub only: the hub would hold the put, the other machines would apply it, and the trees would differ.

Better, and without a list: **within the grace, look at the content.** Base, head and put are in the store.

| Put within 15 minutes on an old base | Verdict |
|---|---|
| keeps every line the head added | apply, as today |
| takes such lines out | hold on every machine |

Then the hub alone merges three-way. Clean: it publishes the merge. Conflict: it stays held and is named. This protects workers' changes too, not only landings.

## 3. Where does it live?

- **The verdict: native, so binary 1, beside `held-base`.** `held_put_carries` in the stage already compares lines; it is only asked for an unknown or missing base. New: ask it within the grace too. Needs new shared vectors for Rust, TypeScript and Python.
- **The merge on the hub: script side.**
- **Until binary 1, a script can shorten the damage, not prevent it:** the hub watches landed paths, sees such a put, and writes the clean merge back within seconds instead of minutes. It must check the merged file before writing. Conflicts go to a person.

## 4. How does the sender learn it?

- **Today: not at all.** The hold is written on the receiving side only (`.cache/f/held-stale.jsonl`, `health.json`).
- **Clean merge:** the merged file reaches the sender as an ordinary newer version based on its own text. No message needed.
- **Held:** the hub sends one line to the sender's inbox (`repo fleet agents send`): path, whose text stands, what to do. It should be sent once per path.
- A session that has the old text in its memory can still save it again. That save is judged by the same rule.

## Open

- Large files: comparing lines costs time on every machine; a size limit is needed, above it the old rule stands.
- Moved lines count as removed: some harmless edits would be held. The clean merge resolves them within seconds.
