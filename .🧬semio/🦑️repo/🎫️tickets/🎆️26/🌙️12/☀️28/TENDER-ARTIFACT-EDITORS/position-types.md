# Position types and work split (coordinator brief)

## Model contract (already implemented in `model.ts`, `artifact.ts`, `schema.json`, `🧪️tests/options.*`)

- `kind: "note"`: a remark between positions (GAEB `Remark`, ÖNORM Vorbemerkung without own number, SIA text-only row). Has title and description only. `code` and `unit` are empty, `quantity` and `price` are 0. A note never opens or closes a section.
- `provisional?: "excluded" | "included"`: Bedarfs-/Eventualposition without or with total (GAEB `Provis` WithoutTotal / WithTotal).
- `group?: string` + `variant?: number` (always both): variant 0 is the Grundposition, 1..99 are Alternativ-/Wahlpositionen (GAEB `ALNGroupNo` / `ALNSerNo`, ÖNORM `pzzv`).
- `counts(item)` / `countedCents(item)` decide what enters totals. `lineCents`/`amount` still return the line value, also of uncounted rows.
- Optional keys are absent when unused, never `undefined`.

A valid file with these types is NOT a commercial warning anymore: it opens, prices, bids, compares and exports as a normal bill.

## Rules for every agent

- Plugin: `/Users/ueli/Documents/semio/✏️s/🔌️plugins/📑️tender`. Read `/Users/ueli/Documents/semio/CLAUDE.md`. English and German strings through the existing `t(en, de)`.
- Work test-first. Run single files with `node --test <file>`. Validate against an independent library or the publisher XSD (`🗑️generated/lv.zip` in this ticket folder, `xmllint`), not only against our own reader.
- The working tree is shared by several agents and people. No git command that changes anything. Never overwrite a whole shared file: use small Edit replacements in `app.ts`, `worker.ts`, `exchange.ts`, `style.css`, and put new UI in new modules.
- Do not touch `/Users/ueli/Documents/tender.semio-tech.com`, do not close the ticket, do not kill processes you did not start. Build only into the scratchpad.
- If `repo` is slow or hangs, use native node, cargo and Chrome at once. At most one cargo build per agent, with your own target directory.
- Write a short markdown note in this ticket folder with what was verified, how, and what is not covered. State failures plainly.
- Temporary output goes to `🗑️generated/<your-name>/`. Delete only your own.
