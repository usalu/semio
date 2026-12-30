# Hub worker capability schema audit

The canonical `🧰️framework/🔨️modules/🔌️plugin-module/🌎️hub-source/🧬️schema/🔣️.json` defines `$defs.PluginModuleWorkerCapabilityV1.const` as `semio.plugin-module-store-capability/v1`. Registry `🌎️hub-source/👷️capability/🟦️.ts` posts this capability and the adjacent service worker uses the same exported constant to respond true on an exact match. The local `👷️capability/🔣️.json` imported by that module is missing. Prefer referencing the existing schema definition where its package boundary permits, avoiding a second source of truth.

A filesystem check of relative imports in TypeScript files under registry `🌎️hub-source` found no other missing target. Read-only inspection; no build or runtime changes.
