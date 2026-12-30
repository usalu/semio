# Flow release admission budget

`🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json` declares a default of 1000 owners and per-`project`/`target` rows with `owners` and a `measured` or `observedAtRefusal` witness. The observed selection is `semio-hub-flow-component:build-site` (without configuration suffix); the current shared WIP adds its exact row at 1100 with `observedAtRefusal: 1035`. Existing examples include a 1200 allowance after 1010 at refusal and a 1700 allowance after 1593 at refusal. The guard matches the exact selected target; the edge counts and heavy admitters are diagnostics rather than separate budget fields. No unrelated ceiling needs to change.

`💰️budget/🧪️tests/🔣️.json` now includes the matching Flow row, and `🧪️tests/🟦️.ts:78` checks it with existing measured-refusal cases, including that an unrelated target gets the default. General budget and admission laws use a Python oracle. The observed 1035 is a stopped traversal, not the completed closure, so the 1100 ceiling still needs confirmation by a successful complete plan. This audit ran no tests and changed no production source.

## Service generation and budget adoption

The graph loader statically imports the budget module and calls its default guard (`🕸️graph/📥️load/🟦️.ts:14,402`); its `sourceRoot` selects project data, not the module implementation (`:251–253,745–748`). The per-host service is pinned to its starting implementation (`⌨️command/🌐️host/🟦️.ts:27`). Read-only `repo service host status` at 21:43 UTC reported PID 69783, code 2a66499d0f0e, started 15:30:49 UTC, before the row was added. That generation cannot adopt the new statically imported row through a source snapshot. This does not establish which generation the active retry selected.

The sealed promotion policy names `repo run repo:install` as an explicit promotion route (`🏛️sealed/🔣️.json`); promoted code starts its own service and the old service retires. No promotion or service mutation was performed in this audit.
