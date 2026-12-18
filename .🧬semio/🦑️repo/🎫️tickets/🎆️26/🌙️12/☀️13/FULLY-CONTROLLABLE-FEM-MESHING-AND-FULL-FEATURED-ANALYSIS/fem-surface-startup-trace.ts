import { decodePackValue } from "@semio-tech/framework/packs";

const [tracePath] = process.argv.slice(2);
if (!tracePath) throw Error("Pass a recorded guest trace");

const trace = await Bun.file(tracePath).json();
for (const actor of trace.calls ?? []) {
  const surfaces = new Map<string, { requests: number[]; patches: number[] }>();
  const surface = (key: string) => {
    let evidence = surfaces.get(key);
    if (!evidence) {
      evidence = { requests: [], patches: [] };
      surfaces.set(key, evidence);
    }
    return evidence;
  };
  for (const call of actor.calls) {
    if (call.function === "admitActorInput" && call.args[0]?.$bytes) {
      const bytes = Buffer.from(call.args[0].$bytes, "base64");
      if (!bytes.includes("surface-visible")) continue;
      const input = decodePackValue(new Uint8Array(bytes)) as unknown as { events?: { tag: string; val?: { surface?: { surface?: string }; bodyKey?: string } }[] };
      for (const event of input.events ?? []) {
        const key = event.val?.surface?.surface;
        if (event.tag === "surface-visible" && key && call.outcome.ok?.ready) surface(key).requests.push(call.seq);
      }
    }
    if (call.function === "poll") {
      for (const patch of call.outcome.ok?.uiPatches ?? []) {
        if (typeof patch.surface?.surface === "string") surface(patch.surface.surface).patches.push(call.seq);
      }
    }
  }
  console.log(JSON.stringify({ actor: actor.actorId, surfaces: Object.fromEntries(surfaces) }, null, 2));
}
