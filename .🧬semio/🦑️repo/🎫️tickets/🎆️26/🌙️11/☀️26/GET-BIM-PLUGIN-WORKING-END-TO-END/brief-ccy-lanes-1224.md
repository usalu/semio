# 🧭️ Brief for the lane agents in `~/.frz/ccy`

Paths: subset root `R` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. Ticket `T` = the folder of this file.

## Rules

- Work only in `~/.frz/ccy`. Never touch `~/.frz/ccx`, nor sources under `/Users/ueli/Documents/semio` (in `T` you write only your own note).
- No cargo, no builds, no git command that changes anything, no build output (disk is tight). `rustfmt --check` on a single file is fine for syntax.
- Read first: your rows in `T/open-rows-after-ccx-1224.md` (files and collisions), `T/lane0-ccy-1224.md` (the crate split just made), `T/brief-1223-features.md` (how a feature is built here).
- Each entry, complete: schema first with all its mirrors, mutation, inference (every dependency declared: family, project and unit inputs included), tool with live preview, properties, reachable by menu **and** keyboard, English **and** German labels (no default language), IFC mapping where it applies, a language-neutral fixture law, and a third-party oracle where one exists (Python: `/Users/ueli/Documents/semio/.venv/bin/python3 -I`; compute by hand where no library is there, and say so).
- No stubs. An entry you cannot finish stays out, or is listed as partial with what is missing.
- New code goes into its own crate where an existing one would pass 262,144 bytes, 32 files or 4000 lines. Paths under 256 characters. No comments inside definitions; docstrings start with a fitting emoji.
- Framework (`🧰️framework`) is off limits: it is broken at the moment.

## Sharing the tree

Four other agents edit `ccy` at the same time, each in a lane of its own.

- Shared files (command registry and manifest, tool registry, `args-bridge`, completeness test, terminology label files, fault notices): add rows with the Edit tool only, small exact replacements. Never rewrite such a file with Write or a script that writes the whole file.
- Do **not** edit the root `Cargo.toml`, `Cargo.lock` or `📋️build-owners.json`: list every new crate and every new dependency in your note, the coordinator of the tree adds them.
- Stay inside the files of your lane otherwise. If you need a change in another lane's file, list it in your note instead.
- The keyboard cursor (`✏️editor/🎮️commands/🧭️cursor-keys`, its bindings, `run_cursor` in gestures) is being restored elsewhere: do not add it or edit it.

## Report

Write `T/lane-<letter>-ccy-1224.md`: per entry what was built (files), its laws, what is partial, new crates and dependencies, changes needed in other lanes. Nothing counts as done: it is written, not compiled. Final answer under 10 lines.
