# Browser controls for relative page navigation

The POC amendment keeps Next Page and Previous Page as app-owned commands. Their manifest constructor sets `in_palette: true` and makes an empty argument list. The amended native window action rosters exclude the command IDs.

The pinned React host’s Window Actions pane takes its entries from `resolveWindowPaneActionsV1`. Its underlying `resolveWindowActions` reads only the current window’s actions and unclaimed app-wide actions. The command catalog reads the separate `app.commands` list, and Shell Search publishes those entries with the address-based `data-command-item-id` attribute. The zero-argument entries call `onCommand(address)` on selection and require no staged Execute form.

The `browser-react-journey.mjs` Window Coverage branch can reuse its existing `selectCommand` helper. Add English `Next Page` and `Previous Page` to `commandLabels`, then activate the applicable Preview or Blueprint dock tab and invoke `selectCommand("nextPage")` or `selectCommand("previousPage")`. The real locators are:

```text
[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.nextPage"]:visible
[role="dialog"] [data-command-item-id="command.app.layout.s.layout.layout@1/*#editor.previousPage"]:visible
```

The pinned command bar forwards addressed commands to its common input funnel with empty arguments. The funnel resolves unnamed window input against the mounted focus in the dispatch view and forwards that window identity to the guest. The current journey already checks that the other view retains its prior page and exercises both keyboard chords. Its exact source-control correction is required before that Window Coverage branch can provide runtime evidence.

Sources inspected in `20261227T113304479Z-38710-tpjim9`, `20261227T113319932Z-39476-hgwuim`, `20261227T113332889Z-40031-uabyqy`, `20261227T113355408Z-41141-ho6yfo`, and `20261227T113416169Z-41998-yim254`. No browser was started.
