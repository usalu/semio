# Native scope reconciliation

The live worker SHA `2014daafb3080df3cc536b651de48bb19bc3b25f5537e8fa89b9692132fba0e1` adds the published-site scope import and same-origin, same-path routing to the original r base. Removing exactly that change recovers the original r base SHA `432aea649107fe0d7bb4ab6b926b2d849f6ec1bcb0a4d01b31701f597989587a`. The existing r fetch owner is a pending new file, rather than a live deletion.

`project-native-scope.ts` preserves that exact delta over the frozen r, pw, q8 and q8 narrow runtime inputs, and checks that removing it recovers each input byte for byte. Its generated manifest SHA is `05854def3f02d2cc7074e8e6500e2fec44da742cbb4079b1d32157b8fab4b7c0` (Repo run `20261229T184742109Z-79055-kzgoer`). These are projections, not applied stages.

The separate q10 overlay at `🗑️generated/q10-native-scope/manifest.json` has manifest SHA `b165a52632d2a127a909874f2ca68fb995fb8b938ee1c8abab4b0c0dd93b9b13`, q10 worker base `7582e17f2bdc4adf64444db6f4d50b191106e75108a1fef8b9729d07fba19025` and postimage `0ca01bb25021e556f76d05c9fb9f86b3d1578c939e634ffaa43e225182bda273`. Repo run `20261229T184822231Z-80659-ohmvio` verified the exact q10 and live pins, reversible scope insertion and TypeScript transpilation.

Repo run `20261229T185003798Z-85731-r97gpf` passed the neutral `q10-native-route.json` cases: same publication, outside path, different origin, unstamped worker, and development route. The test extracts the projected worker's actual core-loading closure, uses the real publication scope function and pw fetch owner, and checks requests against a local HTTP server and a separate SQLite route oracle. Packed loading and compilation are simulated. This does not constitute a full browser, full generated-worker or managed-gate run.
