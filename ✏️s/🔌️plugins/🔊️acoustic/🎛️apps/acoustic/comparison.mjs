import { simulate, validateScene } from "./engine.mjs";
export function compareReference(scene, reference, sourceId, receiverId) {
  if (validateScene(scene).length || validateScene(reference).length) throw new Error("Invalid scene");
  const currentSource = scene.sources.find((s) => s.id === sourceId),
    currentReceiver = scene.receivers.find((r) => r.id === receiverId);
  if (!currentSource || !currentReceiver) throw new Error("Missing current selection");
  const source = reference.sources.find((s) => s.id === sourceId) || reference.sources[0];
  const receiver = reference.receivers.find((r) => r.id === receiverId) || reference.receivers[0];
  const current = simulate({ ...scene, sources: [currentSource], receivers: [currentReceiver] });
  const baseline = simulate({ ...reference, receivers: [receiver] });
  const currentPair = current.pairs[0],
    baselinePair = baseline.pairs.find((p) => p.sourceId === source.id && p.receiverId === receiver.id);
  const metrics = (analysis, pair) => ({ rt60: analysis.bands.find((b) => b.frequency === 1000)?.rt60 ?? null, distance: pair.distance, clarity50: pair.clarity50, clarity80: pair.clarity80, drr: pair.directToReverberant, definition50: pair.definition50 === null ? null : pair.definition50 * 100 });
  return { current: metrics(current, currentPair), baseline: metrics(baseline, baselinePair), analysis: baseline, pair: baselinePair, matched: source.id === sourceId && receiver.id === receiverId };
}
