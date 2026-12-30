# Keyboard ownership fixture

The folded-document test imports a missing neutral JSON fixture. Its authored replacement covers two distinct shells, F10 dispatched at each focused origin and the page, both compact and full menus, two distinct stable trigger IDs and each menu popup remaining within its owning shell. The existing test uses SQLite as its independent identity oracle.

The release-imports scan no longer reports this fixture. On the shared live tree run 20261230T011309193Z-8763-djldsr instead reported nine browser-store custody and library fixture imports, plus the separately generated Flow binding. The queued repo test-file invocation was cancelled and the exact owning Vitest configuration was run in light mode with one worker and long-level inclusion. Run 20261230T011609113Z-35360-eanlev: six cases passed and three failed. F10 directed to shell-a moves focus to shell-b; compact and full triggers each have only one unique ID across two shells. The fixture retains the authored assertions rather than concealing these regressions.

## Resolution

MenuBar now routes its global key listener through the existing shell input ownership rule and assigns each instance stable React IDs. An open trigger identifies the existing context menu surface through aria-controls; the controller accepts the corresponding optional surface ID. The same owned Vitest configuration with a single worker passed all nine cases in run 20261230T011939334Z-64490-minz0k.
