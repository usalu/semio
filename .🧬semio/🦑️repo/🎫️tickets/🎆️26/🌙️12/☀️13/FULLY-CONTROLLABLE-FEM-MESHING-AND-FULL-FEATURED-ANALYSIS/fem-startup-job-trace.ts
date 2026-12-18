import { decodePackValue } from "@semio-tech/framework/packs";

type TraceCall = {
  seq: number;
  function: string;
  args: { $bytes?: string; $int?: string }[];
  outcome: { ok?: {
    ready?: boolean;
    outcome?: { state?: string };
    effects?: { tag: string; val?: { kind?: string; job?: { $int?: string } } }[];
    uiPatches?: { surface?: { surface?: string }; revision?: { $int?: string }; ops?: {
      val?: { node?: { $bytes?: string }; component?: { $bytes?: string } };
    }[] }[];
  } };
};
type JobEvent = { tag: string; val: { job?: bigint | number; outcome?: { tag?: string } } };

const comparisons: { path: string; actor: string; observations: unknown[] }[] = [];
for (const path of process.argv.slice(2)) {
  const trace = await Bun.file(path).json();
  for (const actor of trace.calls ?? []) {
    if (!actor) continue;
    const observations: unknown[] = [];
    for (const call of actor.calls as TraceCall[]) {
      const { seq, args, outcome } = call;
      if (call.function === "poll") {
        for (const effect of outcome.ok?.effects ?? []) {
          if (effect.tag !== "spawn-job" && effect.tag !== "cancel-job") continue;
          observations.push({ seq, stage: effect.tag, job: effect.val?.job?.$int, kind: effect.val?.kind });
        }
        for (const patch of outcome.ok?.uiPatches ?? []) {
          if (patch.surface?.surface !== "fem2d-results") continue;
          for (const op of patch.ops ?? []) {
            const packed = op.val?.component?.$bytes ?? op.val?.node?.$bytes;
            if (!packed) continue;
            const label = Buffer.from(packed, "base64").toString("utf8").match(/(?:Pending|Converged|Failed)[^\u0000-\u001f]{0,80}Residual[^\u0000-\u001f]{0,24}/)?.[0];
            if (label) observations.push({ seq, stage: "results-patch", revision: patch.revision?.$int, label });
          }
        }
      }
      if (call.function === "stepJob" && args[0]?.$int?.length && args[0].$int.length > 10) {
        observations.push({ seq, stage: "step-job", job: args[0].$int, state: outcome.ok?.outcome?.state });
      }
      if (call.function !== "admitActorInput" || !outcome.ok?.ready || !args[0]?.$bytes) continue;
      const bytes = Buffer.from(args[0].$bytes, "base64");
      if (!bytes.includes("job-completed") && !bytes.includes("job-progress")) continue;
      const input = decodePackValue(new Uint8Array(bytes)) as unknown as { events?: JobEvent[] };
      for (const event of input.events ?? []) {
        if (event.tag !== "job-completed" && event.tag !== "job-progress") continue;
        observations.push({ seq, stage: event.tag, job: String(event.val.job), disposition: event.val.outcome?.tag });
      }
    }
    comparisons.push({ path, actor: actor.actorId, observations });
  }
}
console.log(JSON.stringify(comparisons, null, 2));
