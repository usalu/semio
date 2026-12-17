from pathlib import Path

runtime = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🔌️PluginRuntime")

def replace(source, old, updated):
    if source.count(old) != 1:
        raise ValueError(f"Source anchor changed: {old[:80]}")
    return source.replace(old, updated, 1)

effect = runtime / "🛰️runtime-singletons/blob-page-effect.ts"
current = effect.read_text()
updated = replace(current, "  readonly controller: AbortController;\n", "  readonly controller: AbortController;\n  readonly signal: AbortSignal;\n")
updated = replace(updated, "EffectOwner = { controller, current:", "EffectOwner = { controller, signal, current:")
updated += """
/** 🔄️ Settles archive page reads in emission order, retaining every unrelated turn effect. */
export async function settleScopedBlobPageReads<E extends { readonly tag?: string; readonly val?: unknown }>(
  actorId: string, effects: readonly E[],
): Promise<{ readonly effects: readonly E[]; readonly completions: readonly Awaited<ReturnType<typeof completeBlobPagePollEffect>>[] }> {
  const owner = effectOwners.get(actorId);
  if (!owner?.reader || !effects.some(effect => effect.tag === "blob-load")) return { effects, completions: [] };
  const remaining: E[] = [];
  const completions: Awaited<ReturnType<typeof completeBlobPagePollEffect>>[] = [];
  for (const effect of effects) {
    if (effect.tag === "blob-load") completions.push(await completeBlobPagePollEffect(actorId, effect, owner.signal));
    else remaining.push(effect);
  }
  return { effects: remaining, completions };
}
"""
settle = runtime / "🔁️turn-settle/🟦️.ts"
turnCurrent = settle.read_text()
turn = replace(turnCurrent, 'import { decodePackValue } from "@semio-tech/framework/packs";', '''import { decodePackValue } from "@semio-tech/framework/packs";
import { settleScopedBlobPageReads } from "../🛰️runtime-singletons/blob-page-effect.ts";''')
turn = replace(turn, """    retainTurnPresence(result);
    await call?.accept(result.effects);
    const accepted = await acceptPatches?.(result) ?? [];
    if (!isPluginPatchAcceptance(accepted)) return [...accepted, ...typedOperationAcknowledgements(result)];
    for (const turn of accepted.turns) {
      deferredEvents = turn.deferredEvents ?? deferredEvents;
      await call?.accept(turn.effects);
    }
    results.push(...accepted.turns);
    return [...accepted.acknowledgements, ...typedOperationAcknowledgements(result), ...accepted.turns.flatMap(typedOperationAcknowledgements)];""", """    retainTurnPresence(result);
    const scoped = await settleScopedBlobPageReads(actorId, result.effects);
    activation?.assertActive();
    if (scoped.effects !== result.effects) results[results.length - 1] = { ...result, effects: scoped.effects };
    await call?.accept(scoped.effects);
    const accepted = await acceptPatches?.(result) ?? [];
    const acknowledgements = [...scoped.completions, ...typedOperationAcknowledgements(result)];
    if (!isPluginPatchAcceptance(accepted)) return [...accepted, ...acknowledgements];
    for (const turn of accepted.turns) {
      deferredEvents = turn.deferredEvents ?? deferredEvents;
      const scoped = await settleScopedBlobPageReads(actorId, turn.effects);
      activation?.assertActive();
      await call?.accept(scoped.effects);
      results.push(scoped.effects === turn.effects ? turn : { ...turn, effects: scoped.effects });
      acknowledgements.push(...scoped.completions, ...typedOperationAcknowledgements(turn));
    }
    return [...accepted.acknowledgements, ...acknowledgements];""")
driver = runtime / "🚚️handle-turn-drive/🟦️.ts"
driverCurrent = driver.read_text()
drive = replace(driverCurrent, "completeBlobPagePollEffect, openBlobPageEffectOwner }",
                "completeBlobPagePollEffect, openBlobPageEffectOwner, settleScopedBlobPageReads }")
drive = replace(drive, """          results.push(turn);
          const accepted = await acceptUiPatches(instanceId, turn);
          results.push(...accepted.turns);
          acknowledgements = [...accepted.acknowledgements, ...typedOperationAcknowledgements(turn), ...accepted.turns.flatMap(typedOperationAcknowledgements)];""", """          const accepted = await acceptUiPatches(instanceId, turn);
          const completed: ShardEventEnvelope[] = [];
          for (const observation of [turn, ...accepted.turns]) {
            const scoped = await settleScopedBlobPageReads(actorId, observation.effects);
            activation.assertActive();
            results.push(scoped.effects === observation.effects ? observation : { ...observation, effects: scoped.effects });
            completed.push(...typedOperationAcknowledgements(observation), ...scoped.completions);
          }
          acknowledgements = [...accepted.acknowledgements, ...completed];""")

for path, former, new in [(effect, current, updated), (settle, turnCurrent, turn), (driver, driverCurrent, drive)]:
    if path.read_text() != former:
        raise ValueError(f"Shared source changed before write: {path}")
    path.write_text(new)
