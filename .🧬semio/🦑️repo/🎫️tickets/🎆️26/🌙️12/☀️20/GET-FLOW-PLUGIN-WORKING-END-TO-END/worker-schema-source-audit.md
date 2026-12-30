# Worker schema source closure

The live `🧰️framework/🔨️modules/🛰️backbone/🧱️worker-wire/🟦️.ts` imports `📨️worker-messages/📬️archive-event.schema.json`, which is absent. Its sibling `📬️archive-receipt.schema.json` exists in live and the captured cut `/Users/ueli/.l/3f08/c/846f970071d3`. The captured worker-wire imports only the receipt schema and does not contain the event schema. The live receipt test also imports the missing event schema and `📬️archive-coverage.json`; these reflect an incomplete concurrent change. The worker-messages folder owns the receipt schema and tests; no generator was identified for the missing event schema.

The production renderer signed-archive module imports worker encoders from `@semio-tech/framework/backbone`; its package barrel reexports worker-wire. Store worker modules also import worker-wire. The exact Vite entry traversal was not established and no compiler was run.
