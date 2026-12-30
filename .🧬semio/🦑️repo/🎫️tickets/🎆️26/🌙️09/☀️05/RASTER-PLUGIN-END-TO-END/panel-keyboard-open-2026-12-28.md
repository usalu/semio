# Panel keyboard opening

The referenced keyboard-open module was absent. Its two existing callers record tab activation with the shell root and anchor, and the panel passes visibility, selected root tab, body and close callback. Created the missing module with an exclusive file creation. Keyboard-generated activation is recorded per root and anchor; when the matching panel opens, focus moves to its first available control or its body. Escape inside that panel closes it and restores focus after the folded tab remounts. Pointer activation does not move focus. No bundle files were changed.

The React/jsdom fixture and language-neutral activation cases passed 2/2; the previously blocked mounted held-controls suite now loads and passes 20/20. The separate held Space gesture suite passes 5/5. These focused tests do not replace browser accessibility verification.
