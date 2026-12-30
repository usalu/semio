# Authorizer captured TSX and JSX loader

The closure scanner previously chose the TypeScript parser for TSX and the JavaScript parser for JSX. The captured snapshot compiler repeated that mistake. Both now share a path-based selector for TSX, JSX, TS/CTS/MTS and JS, while JSON remains separately handled. The inline type-only capture rule now applies to TSX as well as TS; original snapshot identity and coverage checks are unchanged.

The neutral fixture independently parsed with esbuild failed on TSX and JSX before the change (20261227T050848495Z-85116-o5ipvp) and all seven cases passed afterward (20261227T050916205Z-85883-9t120b). The existing sites suite passed 8 tests and 317 assertions, including independent TypeScript and Python oracles (20261227T051041062Z-89539-b52eo1). The existing actual captured-source round-trip and independent Python hash oracle passed (20261227T051049194Z-89891-hc4nny).

A small actual snapshot compiler test captured TSX and JSX sources, changed their live dependency after capture, verified the output still held the captured value, and verified tampered captured bytes were refused (20261227T051113767Z-90691-2cx26y). As in the existing compiler unit, only resource-control issuance is mocked; capture, snapshot validation and compilation run normally. No full promotion or full typecheck ran.
