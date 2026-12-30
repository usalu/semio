# A writer says which version it started from

Short design, not part of the sync chain. Reason: `dec22-0545.md`. The replica takes the version it last applied as the base of every edit. A program that writes from an older copy therefore overwrites newer work and looks correct.

## Where our own programs write many files (looked up on 23 Dec by search, not a full list)
| Writer | Place under `🦑️repo/🔨️modules` | Knows its base today? |
|---|---|---|
| `repo land` | `📚️library/🏗️build/🚉️land` | **Yes**: hash of every path when it was staged (`LandStageV1.bases`), refuses a stale one (`LandBaseProblemV1`). The replica does not learn of it. |
| Code style | `📚️library/🎛️commands/🧹️code-style` | No. Prettier reads and writes the file itself. |
| Generators | `📚️library/🎛️commands/🏭️generate`, `📚️library/🏗️authoring/📦️crate-tree/🧱️scaffold` | No. Plain writes; the scaffold protects new files only. |
| Moves | `🚚️move`, MCP `section_*`, `file_integrate` | Not looked at. |
| Replica: apply, merge, restore | `🤝️shared-worktree/🔁️replica` | Yes, has its own records. |
| Turn scripts and agents | ticket folders, any editor or shell | No. |

## One write function
`write_set(root, reason, entries)` with entries `{path, base: sha256 | null, content | delete | link}`, in Rust and TypeScript, one schema. `base` is the hash of the bytes the writer **read**, never a hash taken just before writing.

1. Take the write lock for the set, read every file now, compare with `base`.
2. Same: goes on. Different: three-way merge from the base if its bytes are known and the merge is clean, else refuse the whole set, naming the files.
3. Put a declaration in place first: `.cache/f/writes/<id>.json` `{version, id, writer, reason, atMs, entries: [{path, base, after}]}`.
4. Write each file to a temporary file, sync, rename. Previous bytes are kept for an undo.
5. Mark the declaration complete. An abort in the middle leaves an incomplete declaration, which can be continued or undone.

`repo land` has steps 1, 2 (refusal) and 4 already; it moves onto this function, so there is one and not two.

## What the replica does with it
- Content equal to `after` of a complete declaration: the declared base is the base of the event. If the shared head is newer than that base, it is a real conflict and is merged or held, not published over the head.
- One declaration is one change set.
- An incomplete declaration: its files wait.
- No declaration, or other content than declared: as today, with the hold for large replacements (`hold-design.md`). A declaration never releases a hold.
- It is information from the same machine, not proof. A wrong declaration must not do more damage than none.

## Tools that write by themselves
Formatters and foreign generators run on a copy of the files in a scratch folder; the result goes through `write_set` with the hashes of the copy. For people and agents: `repo write --from <folder> --bases <file>`, so that a turn script does not write by hand.

## Order
1. Schema, shared cases, Python oracle. 2. Rust function, `repo land` moves onto it. 3. Replica reads declarations. 4. Generators, code style, moves. 5. `repo write` for scripts. 6. A law: writing many files of the tree without this function turns a test red, with named exceptions.

## Limits
Editors, shells and foreign tools stay undeclared. For them the hold remains the protection.
