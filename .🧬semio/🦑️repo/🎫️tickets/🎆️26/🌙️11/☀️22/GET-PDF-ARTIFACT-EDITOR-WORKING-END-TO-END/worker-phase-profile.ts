import { writeFile } from "node:fs/promises";
import type { Protocol } from "playwright-core/types/protocol";

type Target = Protocol.Target.TargetInfo;
type Profile = Protocol.Profiler.Profile;
type Reply = { id?: number; result?: unknown; error?: { message: string }; method?: string; params?: unknown; sessionId?: string };
type Worker = { url: string; session: string; startedAt: number };
type WasmScript = Pick<Protocol.Debugger.scriptParsedPayload, "scriptId" | "url" | "hash" | "length" | "codeOffset">;

/** 🔌️ Gets the opt-in port for a separate Chromium diagnostic browser. */
export function workerProfilePort(env: NodeJS.ProcessEnv): number | undefined {
  const value = env.PDF_JOURNEY_PROFILE_PORT;
  if (value === undefined) return undefined;
  const port = Number(value);
  if (!/^[0-9]+$/u.test(value) || port < 1024 || port > 65535 || (env.PDF_JOURNEY_ENGINE ?? "chromium") !== "chromium") throw new Error("PDF_JOURNEY_PROFILE_PORT needs a free Chromium loopback port between 1024 and 65535");
  return port;
}

/** 🔬️ Records CPU samples for each Chromium worker incarnation without replacing editor responses. */
export async function workerProfiles(port: number) {
  const endpoint = await fetch(`http://127.0.0.1:${port}/json/version`, { signal: AbortSignal.timeout(5000) });
  if (!endpoint.ok) throw new Error(`Chromium debugging endpoint returned ${endpoint.status}`);
  const { webSocketDebuggerUrl } = await endpoint.json() as { webSocketDebuggerUrl: string };
  const address = new URL(webSocketDebuggerUrl);
  if (address.protocol !== "ws:" || address.hostname !== "127.0.0.1" || Number(address.port) !== port) throw new Error("Chromium reported a nonlocal debugging endpoint");
  const socket = new WebSocket(address);
  await new Promise<void>((resolve, reject) => {
    const timer = setTimeout(() => { socket.close(); reject(new Error("Chromium debugging socket timed out")); }, 5000);
    socket.addEventListener("open", () => { clearTimeout(timer); resolve(); }, { once: true });
    socket.addEventListener("error", () => { clearTimeout(timer); reject(new Error("Chromium debugging socket failed")); }, { once: true });
  });
  const commands = new Map<number, (reply: Reply) => void>();
  const workers = new Map<string, Worker>();
  const wasmScripts = new Map<string, Map<string, WasmScript>>();
  const seen = new Set<string>();
  const failures: { target: string; reason: string }[] = [];
  const pending = new Set<Promise<void>>();
  const windows: { phase: string; startedAt: number; stoppedAt: number; profiles: { target: string; url: string; startedAt: number; profile: Profile; scripts: WasmScript[] }[] }[] = [];
  let phaseStartedAt = performance.now();
  let next = 0;
  let closed = false;
  const stamp = () => performance.timeOrigin + performance.now();

  const send = <T>(method: string, params = {}, sessionId?: string) => new Promise<T>((resolve, reject) => {
    const id = ++next;
    const finish = (reply: Reply) => {
      clearTimeout(timer);
      commands.delete(id);
      if (reply.error) reject(new Error(`${method}: ${reply.error.message}`));
      else resolve(reply.result as T);
    };
    const timer = setTimeout(() => finish({ error: { message: "no reply in 5 s" } }), 5000);
    commands.set(id, finish);
    try { socket.send(JSON.stringify({ id, method, params, sessionId })); }
    catch (error) { finish({ error: { message: String(error) } }); }
  });

  socket.addEventListener("close", () => {
    for (const command of commands.values()) command({ error: { message: "debugging socket closed" } });
  });

  const failure = (target: string, error: unknown) => {
    if (failures.length < 40) failures.push({ target, reason: String(error) });
  };
  const attach = (target: Target) => {
    if (closed || !/^(?:worker|shared_worker|service_worker)$/u.test(target.type) || seen.has(target.targetId)) return;
    seen.add(target.targetId);
    const process = (async () => {
      const { sessionId } = await send<Protocol.Target.attachToTargetReturnValue>("Target.attachToTarget", { targetId: target.targetId, flatten: true });
      await send("Profiler.enable", {}, sessionId);
      await send("Profiler.setSamplingInterval", { interval: 2000 }, sessionId);
      await send("Profiler.start", {}, sessionId);
      workers.set(target.targetId, { url: target.url, session: sessionId, startedAt: stamp() });
    })().catch(error => failure(target.targetId, error));
    pending.add(process);
    void process.then(() => pending.delete(process));
  };

  socket.addEventListener("message", event => {
    const reply = JSON.parse(String(event.data)) as Reply;
    if (reply.id !== undefined) commands.get(reply.id)?.(reply);
    if (reply.method === "Target.targetCreated") attach((reply.params as Protocol.Target.targetCreatedPayload).targetInfo);
    if (reply.method === "Debugger.scriptParsed" && reply.sessionId) {
      const { scriptId, url, hash, length, codeOffset, scriptLanguage } = reply.params as Protocol.Debugger.scriptParsedPayload;
      if (scriptLanguage === "WebAssembly") wasmScripts.get(reply.sessionId)?.set(scriptId, { scriptId, url, hash, length, codeOffset });
    }
  });
  try {
    await send("Target.setDiscoverTargets", { discover: true });
    const { targetInfos } = await send<Protocol.Target.getTargetsReturnValue>("Target.getTargets");
    targetInfos.forEach(attach);
  } catch (error) {
    socket.close();
    throw error;
  }

  const identities = async (target: string, session: string) => {
    const scripts = new Map<string, WasmScript>();
    wasmScripts.set(session, scripts);
    try {
      await send("Debugger.enable", {}, session);
      await send("Debugger.disable", {}, session);
    } catch (error) {
      failure(target, error);
    } finally {
      wasmScripts.delete(session);
    }
    return [...scripts.values()];
  };

  return async (phase: string, output?: string) => {
    if (closed) return;
    if (output) closed = true;
    await Promise.all([...pending]);
    const stoppedAt = stamp();
    const profiles = await Promise.all([...workers.entries()].map(async ([target, worker]) => {
      try {
        const { profile } = await send<Protocol.Profiler.stopReturnValue>("Profiler.stop", {}, worker.session);
        const scripts = await identities(target, worker.session);
        if (!output) {
          await send("Profiler.start", {}, worker.session);
          workers.set(target, { ...worker, startedAt: stamp() });
        }
        return { target, url: worker.url, startedAt: worker.startedAt, profile, scripts };
      } catch (error) {
        workers.delete(target);
        failure(target, error);
        return undefined;
      }
    }));
    windows.push({ phase, startedAt: performance.timeOrigin + phaseStartedAt, stoppedAt, profiles: profiles.filter(profile => profile !== undefined) });
    phaseStartedAt = performance.now();
    if (output) {
      socket.close();
      await writeFile(output, JSON.stringify({ windows, failures }));
    }
  };
}
