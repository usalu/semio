import { ShardRouting } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🧭️routing/🟦️.ts";
import { ShardRequestTransport } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/📬️request-transport/🟦️.ts";

const worker = (source: string): Worker => new Worker(URL.createObjectURL(new Blob([source], { type: "text/javascript" })));
function harness(source: string) {
  let report!: (message: string) => void;
  const trapped = new Promise<string>(resolve => { report = resolve; });
  let beat!: () => void;
  const heartbeat = new Promise<void>(resolve => { beat = resolve; });
  const state: any = { shards: [], actorShard: new Map(), actorActivations: new Map(), exclusiveIndices: new Set(), nextRoundRobin: 0, pending: new Map(), now: () => performance.now(), createWorker: () => worker(source), onActorTrap: (_: string, message: string) => report(message) };
  const hub: any = { state, watchdog: { noteLiveness() {}, recordHeartbeat() { beat(); } }, effects: { abortOutstandingEffects() {} } };
  hub.routing = new ShardRouting(hub);
  const transport = new ShardRequestTransport(hub), slot = transport.spawnShard(0);
  state.shards.push(slot);
  return { state, hub, transport, slot, trapped, heartbeat };
}
const delay = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));
const deadline = <T>(promise: Promise<T>) => Promise.race([promise, delay(3000).then(() => { throw new Error("worker timeout"); })]);

(window as any).runShardStartupScenario = async () => {
  const bad = harness(`postMessage({kind:"trap",actorId:"*",activationGeneration:null,message:"worker startup requires JSPI"}); throw Error("redacted crash");`);
  const message = await deadline(bad.trapped);
  await delay(50);
  let refusal = "";
  try { bad.hub.routing.assignShard("first"); } catch (error) { refusal = (error as Error).message; }
  bad.slot.worker.terminate();
  if (message !== "worker startup requires JSPI" || refusal !== message || bad.state.actorShard.size !== 0) throw new Error(`startup trap mismatch: ${message} / ${refusal}`);

  const old = harness(`setTimeout(() => postMessage({kind:"trap",actorId:"*",activationGeneration:null,message:"old startup"}), 200);`);
  const cancelled = new AbortController();
  cancelled.signal.addEventListener("abort", () => { old.transport.failShard(old.slot, new DOMException("cancelled", "AbortError")); old.slot.worker.terminate(); }, { once: true });
  cancelled.abort();
  old.state.createWorker = () => worker(`postMessage({kind:"heartbeat",turnSeq:1});`);
  const successor = old.transport.spawnShard(0);
  old.state.shards[0] = successor;
  await deadline(old.heartbeat);
  await delay(300);
  const selected = old.hub.routing.assignShard("successor");
  successor.worker.terminate();
  if (!cancelled.signal.aborted || selected !== successor || !successor.available || old.state.actorShard.get("successor") !== 0) throw new Error("cancelled predecessor affected successor");
  return { startup: refusal, cancellation: cancelled.signal.aborted, successor: selected.index };
};
