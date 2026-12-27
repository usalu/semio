# Desktop CAD workspace coverage

The exact native rc8 run `20261226T222842334Z-74021-teohzd` on release `f84e0e18924d` passed the desktop mouse and phone touch Shape checks. Its desktop witness clicked the Shape dock tab and advanced Line in the Shape viewport. Its phone witness started with Shape visible and advanced Line with a touch. The current responsive driver targets only that pane.

The December 9 reused-host qualification recorded 52/52 English and German verdicts. The authored CAD time-travel witness lists all four surfaces and drives Building’s Place Column and Energy’s Construct External Wall. Structure Classic is a mounted-surface check in that witness. The ticket’s broader `cad-tools-acceptance.mjs` also waits for all four viewports during startup at line 464. This evidence leaves public tab switching and a real pointer landing in each non-Shape pane on the new native stage pending.

The desktop editor’s default layout declares the four windows in `✏️s/🔌️plugins/📐️cad/…/✏️editor/🎭️modes/✏️edit/🦀️.rs`. Each window definition declares the English label and stable window kind ID. The shared UI’s `🎨️Canvas/⚓️dock/🟦️.tsx` exposes the accessible button with role `tab`, calls `activateWindow` on click, and distinguishes active stack content (`aria-selected`) from the globally active workspace (`data-active`). The existing CAD time-travel surface fixtures use the same `window:cad-play-*` IDs.

Run the new probe against the exact stage and release ID from the ticket with the same desktop Chrome settings as the responsive check.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2200 --cpu=2 -- repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/cad-workspaces-browser-dec26.mjs "$stage" "$release"
```

The probe opens the default editor, activates Building, Energy, Structure Classic and Shape through locator clicks on the named dock tabs, observes the active tab, and requires a trusted mouse event in each exact visible 3D viewport. It records instance counts even when a pane has an empty scene. It covers browser routing and pointer delivery. Design-tool authoring still uses the separate time-travel witness. Node syntax validation passed in run `20261226T224049950Z-32531-q2khjf`. Browser execution is pending.
