# Retirement trace owner recovery

`PluginRuntime/🧺️handle-ui-intake/🟦️.ts` imports two functions from a missing `🔍️retirement-trace/🟦️.ts`. The same completion marker is also called by ShellHost session switching. The retained d750 predecessor has an inline completion marker: localStorage `SEMIO_RUNTIME_DIAGNOSTICS` or `SEMIO_RUNTIME_DIAGNOSTICS_INSTANCE_RETIREMENT` equal to `1`, `performance.getEntriesByName(name, "mark")`, clear that name at 128 entries, `performance.mark(name, { detail: { pluginId, instanceId } })`, with all tracing failures swallowed.

The newer per-turn marker has seven call sites with plugin, instance, step and phase, but no retained implementation, event name, sampling rule or test was found in the accessible cuts and ticket. Restoring only the known completion hook leaves the module unresolved; inventing a per-turn trace changes the requested exact-recovery scope. No production edit was made pending the owner decision.

The d750 compile drained with exit 101 and no additional Rust error beyond the archive parent E0432.

## Restored trace owner

The completion trace now uses the exact retained switch, marker detail and 128-entry reset. The intentionally new per-turn event name is `semio.instance.lifecycle.turn`, carrying `{pluginId, instanceId, step, phase}` from the call site; it shares the opt-in switch and bound. Both functions swallow storage and performance failures. The neutral fixture and AJV-backed tests pass 5 tests / 10 assertions, including both switches and throwing hosts. The trace module passes standalone strict TypeScript. Checking both production consumers resolves the former missing import but still reports unrelated `hub-port-and-document-backbone/🟦️.ts:309 TS2339`, missing `windowCurrent` on `ShellEffectOwnerForward`. No release was launched.

## Recovered after shared-source drift

The completion export disappeared again while the per-turn trace remained. Its existing neutral test first failed at module linkage. Restored only `markRetirementV1` with the previously recorded exact switch, bounded mark, detail and failure behavior; left the current turn implementation intact. The neutral/Ajv test passed 5 tests / 10 assertions, and strict TypeScript for both actual trace consumers passed.
