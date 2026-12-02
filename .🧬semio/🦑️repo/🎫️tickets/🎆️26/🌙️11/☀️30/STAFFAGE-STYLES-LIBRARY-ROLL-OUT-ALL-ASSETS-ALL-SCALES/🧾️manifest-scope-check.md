# 🎯️ Filtered Manifest Check

The shared JSON fixture covers unfiltered strictness, asset and style selection, missing `realistic`, selected duplicates, and style-only selection. `🧪️manifest-scope.ts` checks each case through `manifestStylesIssues` and independently through Ajv exact-set validation.

Before adding the scope helper, `repo tools exec --light bun -- T2/🧪️manifest-scope.ts` exited 1 because the helper did not exist. After the change, all six cases passed with the native validator and Ajv.

The rollout gate's new routing regression exposed an implicit style filter in a default `--validate` run. The gate now passes `--style` only when requested. All six Python tests passed, including the default strict and explicit filtered commands.

A live scoped check with `repo tools exec --light bun -- T2/🧰️check-styles-all.ts --asset walking-commuter --style goofy` exited 0 and counted the selected manifest row.

```text
styles 6, renditions 1, scales 4, manifest rows 1, problems 0, 0.9 s
```
