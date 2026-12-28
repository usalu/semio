# Editor utility labels and program ownership

## Decisions and implementation

A window offers only the utility IDs listed by its kind, in that order. The native renderer now uses the same group label lookup as the web renderer for authored labels. The first inline group label in the app registry wins, even when that utility belongs to another window. The app’s group dictionary supplies the next choice. A single visible utility retains its own name. The shared English and German fixture checks the labels and the exact visible IDs.

The owned Rust schema rows were missing both the application’s utility group dictionary and the action’s held-key repeat flag. The wire definitions already declared them. The projection now includes the localized dictionary and optional boolean. The latter is omitted when false. The editor-fields.tsv contract is checked by the Rust projection tests and the independent TypeScript parser.

The editor plugin lifecycle now validates replacements and withdrawals together before publishing. A stale dependency, duplicate removal or conflicting replacement rejects the whole batch. Group operations protect editor instances and unfinished extension calls per handle. The group checks eligibility again during retirement. I used the same dependency rules for reload and unload, so a group cannot retire the required dependency of an active outsider. Discovery preserves omitted tags and dependency metadata from admitted entries while respecting explicit empty lists. The provider admission check still controls which entries can be retained. No production runtime dependency was added.

## Verification

- The wider renderer diagnostic run went from 12 errors to zero across 1,158 selected sources in a 7,941-file TypeScript program. The focused run checked 21 sources in a 4,333-file program with zero errors. These checks cover selected files, not a complete monorepo build.
- The independent editor-projection.cjs exporter read the repository’s ordered schema tables and reproduced all 230 original declarations byte for byte before changes. Its initial field assertion failed for ActionDefinition.repeatMerges. I used this exporter to regenerate the manifest after updating the source rows. It verified the resulting 113,074 bytes and both field types using the TypeScript compiler API.
- Four new publication cases failed before the registry change. Vitest passed 89 tests covering utility registries, activity, publication, group steps and retirement. Bun passed 48 planning, dependency and discovery cases including independent SQLite, Graphlib and Ajv checks.
- Separate regression runs passed 223 pane and artifact tests, 212 input tests, 381 interpreter tests and 259 UI tests. The browser test passed the 12 isolated panel geometry cases. These runs can overlap. Test output included React act configuration, duplicate Three.js and unknown layers element warnings.
- Tree-sitter parsed the changed native code, projection, test and isolated exporter sources. Both the framework generation and native window test requests timed out at the repository interface after 300 seconds. I cancelled the isolated compiler request after more than six minutes waiting for its 3,584 MB reservation. No matching target or compiler waiter remained in the scheduler and capacity snapshots. The session had no grants, leases or sandboxes. The temporary generated folder was removed.

## Remaining scope

The canonical Rust export test and the live native utility group test still need to run. The independent generation check cannot establish native compilation. Full editor-by-editor interaction, browser rendering of actual applications and cross-platform builds remain open. See [pane retirement](pane-retirement.md) and [input and panel geometry](input-owner.md) for connected work.
