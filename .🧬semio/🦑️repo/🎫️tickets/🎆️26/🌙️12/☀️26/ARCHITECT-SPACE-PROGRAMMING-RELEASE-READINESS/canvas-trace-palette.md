# Canvas trace palette linkage

The complete live FrameworkOS Shell refused to import because Canvas2d's trace layer expected `resolveToolRunTracePalette` and its type from the shared trace owner, and that owner exported neither. The failing real Shell import is `20261228T143439328Z-86615-wy04lj`. The neutral reproduction also showed both missing palette behavior and mounted import refusal (`20261228T143618379Z-91263-du9e5b`).

The shared trace owner now resolves its existing testing, success, warning, danger and highlight tokens through the established batched color resolver. Canvas passes its shell appearance root through the existing call site and retains responsibility for invalidating its cached palette. No verdict, visibility, camera, or fade policy changed.

The language-neutral RGB table, independent SQLite formatter and actual live Canvas2d trace module import passed two tests and three assertions (`20261228T143706313Z-94219-i9fix2`). The full Shell import advanced to a separate missing `useWindowInputRegisterV1` export (`20261228T143637245Z-92005-vzmc5d`), tracked separately. The sealed Architect release component was not changed and the current packaged site has not been built.
