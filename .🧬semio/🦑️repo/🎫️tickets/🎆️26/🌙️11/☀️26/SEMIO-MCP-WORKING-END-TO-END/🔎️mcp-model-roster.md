# 🔎️ MCP staging fails with "Exact complete model roster required"

## Symptom

`repo dev mcp stdio os` ended with `Original process admission closed - first failure: Exact complete model roster required` and `unavailable: staging exited with status 1`.

## Cause

- Thrown by `readRetainedComponentModelV1` in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/👓️reading/🟦️.ts`. The roster of a published model is every `Protocol` name of `📦️model/🧬️schema/🔣️.json` (component, descriptor, descriptorPack, receipt, `🧾️sources.json`), plus the optional actor image and pin binding.
- Two models are published under `.cache/b/p/m/browser/prototype/component-models/`: `note` (`6d8a4f7a...`) and `stdio` (`ff2dca26...`), built on 2026-12-01 and 2026-12-02. Both predate the `sources` entry, so neither has `🧾️sources.json`. They are not a catalog problem: `stdio-text` has no model of its own yet.
- `withMcpComponentEnvironmentV1` (`🌉️mcp/📡️stdio/📦️component-models/🟦️.ts`) verified every published model of the catalog and let the first verification failure abort the whole staging. A model that has not been republished under the current protocol therefore blocked every tool, not just its plugin.

## Fix

The environment now withholds a model that fails verification, writes one line naming the plugin and the reason to stderr, and stages the rest. Cancellation still propagates. The two stale models stay unusable until the component-model build republishes them in the current format (the pending note build, then stdio); no compatibility reader was added.
