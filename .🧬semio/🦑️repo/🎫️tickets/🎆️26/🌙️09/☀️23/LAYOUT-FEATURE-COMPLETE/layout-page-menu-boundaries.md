# Page arrangement at document boundaries

The page-list context menu enabled **Move Page Up** on the first row and **Move Page Down** on the last row. It enabled **Delete Page** on a one-page document. The arrangement command rejected each action with a localized fault, which meant a user could select a control that could never succeed.

The menu and command now share the same position guard. At a boundary, existing rows remain focusable and display the English or German reason using the framework’s accessible disabled-menu contract. The first and last pages keep their available move direction in a multipage document. The sole page still offers Duplicate Page. The menu resolves the hit’s page ID against the current document before offering actions. Available actions continue to use the clicked row ID and mounted Blueprint target. Arrangement history and resulting page focus continue through the existing retained command route.

The neutral page-menu fixture covers all six positions for one, two and three pages. The mounted editor test checks the actual app menu in both languages and compares each refusal with the command. It also dispatches an enabled move of the middle page and performs Undo through the shell fixture.

- The Lodash ordered-list oracle rejected the original single-page menu, where all three forbidden actions were enabled. Invocation `20261227T120943063Z-78262-3336z2`.
- After the change, the independent oracle passed all six boundary cases with the production guard and both languages. Invocation `20261227T121032115Z-81307-a7q2l9`.
- The existing shell-routing oracle still passed its seven window routes. JSDOM ran the real tree keyboard handler and matched right-click, Shift+F10 and Menu key targets. Invocation `20261227T121038202Z-81864-l3hokv`.
- Tree-sitter parsed all four changed Rust files. Invocation `20261227T121032101Z-81305-lv38am`.

Run the lightweight witnesses from the repository root.

```sh
repo tools exec --light --language=en node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/layout-page-menu-boundaries-oracle.mjs'
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/layout-page-menu-oracle.mjs'
```

The mounted native test and physical browser interaction require a build with the live changes.

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor-tests page_menu_boundaries::
```

In a Blank Layout, right-click the visible page tree item matching `[role="treeitem"][id$="/layout-document.page.page-1"]`. In the visible menu, **Move Page Up**, **Move Page Down** and **Delete Page** should each have `aria-disabled="true"` and an accessible description. Focus one disabled item and press Enter. The menu should stay open and the page count should stay at one. Use **Duplicate Page** from the same menu to create a second page, then open its menu with Shift+F10. **Move Page Up** should now be enabled and **Move Page Down** disabled. Activate the upward move, then Undo and verify the prior order. Repeat the boundary checks in German if that locale is active.
