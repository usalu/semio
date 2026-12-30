# Block5D original BRep picker discoverability

The empty-space context menu already used all nine permitted root rows, with separate mesh and block import commands. Those two commands now sit beside the existing `openImportBrep` command in an Import submenu. The group is available beyond an empty document, has three rows, and leaves eight root rows. `Menu::command` resolves the BRep label from the existing declared command rather than restating it; its existing `OriginalMedia` host-ingress requirement and picker route remain unchanged.

The EN/DE neutral fixture and actual Rust context-menu tests now assert the group label, row order, picker action and required ingress. A lightweight live-source structural test with the Ajv fixture oracle passed in run `20261230T015228170Z-1358-2pbalp`. This does not execute the Rust menu; those new Rust tests and a mounted interaction await the managed 5D build.

The exact existing editor source scanner reported 26 files, 257,960 bytes and 3,902 active lines in run `20261230T015104148Z-95963-ede17z`, under the 32-file, 262,144-byte and 4,000-line limits at that point in the shared worktree.
