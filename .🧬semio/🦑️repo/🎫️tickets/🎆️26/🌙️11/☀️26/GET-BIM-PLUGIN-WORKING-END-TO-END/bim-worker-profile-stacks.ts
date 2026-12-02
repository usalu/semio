import { join } from "node:path";

type Frame = { functionName: string; url?: string; columnNumber?: number; codeType: string };
type ProfileNode = { id: number; parent?: number; callFrame: Frame };
type TraceEvent = { pid: number; tid: number; id?: string; name: string; args: { name?: string; data?: { cpuProfile?: { nodes?: ProfileNode[]; samples?: number[] }; timeDeltas?: number[] } } };
type Sample = { count: number; time: number; stack: Frame[] };
const generated = join(import.meta.dirname, "🗑️generated");
const input = Bun.argv[2] ?? join(generated, "bim-worker-profile-house.json");
const events = JSON.parse(await Bun.file(input).text()).traceEvents as TraceEvent[];
const threadNames = new Map(events.filter(event => event.name === "thread_name").map(event => [`${event.pid}:${event.tid}`, event.args.name]));
const profiles = Map.groupBy(events.filter(event => event.name === "ProfileChunk"), event => `${event.pid}:${event.tid}:${event.id}`);
const summaries = [...profiles].map(([key, events]) => {
  const nodes = new Map(events.flatMap(event => event.args.data?.cpuProfile?.nodes ?? []).map(node => [node.id, node]));
  const stacks = new Map<string, Sample>();
  const presence = new Map<string, number>();
  let samples = 0;
  for (const event of events) {
    const data = event.args.data;
    (data?.cpuProfile?.samples ?? []).forEach((sample, index) => {
      samples++;
      const stack: Frame[] = [];
      for (let node = nodes.get(sample); node; node = node.parent === undefined ? undefined : nodes.get(node.parent)) stack.push(node.callFrame);
      if (!stack.some(frame => frame.codeType === "wasm")) return;
      const key = stack.map(frame => frame.functionName).join(";");
      const existing = stacks.get(key) ?? { count: 0, time: 0, stack };
      existing.count++;
      existing.time += data?.timeDeltas?.[index] ?? 0;
      stacks.set(key, existing);
      for (const name of new Set(stack.filter(frame => frame.codeType === "wasm").map(frame => frame.functionName))) presence.set(name, (presence.get(name) ?? 0) + 1);
    });
  }
  return {
    key,
    name: threadNames.get(key.split(":").slice(0, 2).join(":")),
    samples,
    wasmSamples: [...stacks.values()].reduce((total, entry) => total + entry.count, 0),
    frequent: [...presence].sort((a, b) => b[1] - a[1]).slice(0, 30),
    stacks: [...stacks.values()].sort((a, b) => b.count - a.count).slice(0, 25),
  };
}).sort((a, b) => b.wasmSamples - a.wasmSamples);
await Bun.write(input.replace(/\.json$/, "-summary.json"), JSON.stringify(summaries, null, 2));
for (const { key, name, samples, wasmSamples, frequent } of summaries) if (wasmSamples > 0) console.log({ key, name, samples, wasmSamples, frequent: frequent.slice(0, 14) });
