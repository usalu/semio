import { mkdir, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { resolve, join } from "node:path";
import { pathToFileURL } from "node:url";

type Json = any;
const load = (name: string) => import(pathToFileURL(resolve(name)).href);
const { repoPlaywrightBrowsersPath } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🌿️environment/🟦️.ts");
process.env.PLAYWRIGHT_BROWSERS_PATH = repoPlaywrightBrowsersPath(process.cwd());
const { browserLaunchOptionsV1, launchBrowserV1 } = await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts");
const output = join(import.meta.dirname, "🗑️generated");
const url = process.env.BIM_SMOKE_URL ?? "http://127.0.0.1:6302/?example=house";
const delay = Number(process.env.BIM_DEBUG_DELAY ?? 22000);
await mkdir(output, { recursive: true });

const portServer = createServer();
const port = await new Promise<number>(done => portServer.listen(0, "127.0.0.1", () => done((portServer.address() as { port: number }).port)));
await new Promise<void>(done => portServer.close(() => done()));
const options = browserLaunchOptionsV1();
const browser = await launchBrowserV1({ ...options, args: [...options.args, `--remote-debugging-port=${port}`, "--remote-debugging-address=127.0.0.1"] });
try {
  const { webSocketDebuggerUrl } = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json() as { webSocketDebuggerUrl: string };
  const wire = new WebSocket(webSocketDebuggerUrl);
  const opened = new Promise<void>((done, fail) => {
    wire.onopen = () => done();
    wire.onerror = fail;
  });
  let serial = 0;
  const replies = new Map<number, (message: Json) => void>();
  const events = new Map<string, (message: Json) => void>();
  wire.onmessage = event => {
    const message = JSON.parse(String(event.data));
    if (message.id !== undefined) replies.get(message.id)?.(message);
    if (message.method) events.get(`${message.sessionId ?? ""}:${message.method}`)?.(message.params);
  };
  const send = (method: string, params: Json = {}, sessionId?: string, timeout = 5000): Promise<Json> => new Promise((done, fail) => {
    const id = ++serial;
    const timer = setTimeout(() => {
      replies.delete(id);
      fail(Error(`Timed out: ${method}`));
    }, timeout);
    replies.set(id, message => {
      clearTimeout(timer);
      replies.delete(id);
      if (message.error) fail(Error(`${method}: ${JSON.stringify(message.error)}`));
      else done(message.result);
    });
    wire.send(JSON.stringify({ id, method, params, sessionId }));
  });
  await opened;
  const page = await browser.newPage();
  const response = await page.goto(url, { waitUntil: "domcontentloaded", timeout: 120000 });
  if (!response?.ok()) throw Error(`Navigation returned ${response?.status()}`);
  await page.waitForTimeout(delay);
  const { targetInfos } = await send("Target.getTargets");
  const workers = targetInfos.filter(target => target.type === "worker" && decodeURIComponent(target.url).endsWith("shard-worker.js"));
  const results = await Promise.all(workers.map(async target => {
    try {
      const { sessionId } = await send("Target.attachToTarget", { targetId: target.targetId, flatten: true });
      await send("Debugger.enable", {}, sessionId);
      let timeout;
      const pause = new Promise<Json>((done, fail) => {
        timeout = setTimeout(() => fail(Error("no pause event")), 8000);
        events.set(`${sessionId}:Debugger.paused`, done);
      });
      void send("Debugger.pause", {}, sessionId).catch(() => undefined);
      let frames;
      try {
        ({ callFrames: frames } = await pause);
      } finally {
        clearTimeout(timeout);
        events.delete(`${sessionId}:Debugger.paused`);
      }
      const result = await Promise.all(frames.slice(0, 60).map(async frame => ({
        functionName: frame.functionName,
        location: frame.location,
        scope: await Promise.all(frame.scopeChain.filter(scope => scope.type === "local").map(async scope => {
          if (!scope.object.objectId) return scope.object;
          return await send("Runtime.getProperties", { objectId: scope.object.objectId, ownProperties: true }, sessionId).catch(error => ({ error: String(error) }));
        })),
      })));
      await send("Debugger.resume", {}, sessionId).catch(() => undefined);
      return { target: target.targetId, result };
    } catch (error) {
      return { target: target.targetId, error: String(error) };
    }
  }));
  await writeFile(join(output, "bim-worker-debug-house.json"), JSON.stringify(results, null, 2));
  console.log(JSON.stringify(results.map(entry => ({ target: entry.target, error: entry.error, frames: entry.result?.length, stack: entry.result?.slice(0, 8).map(frame => frame.functionName) }))));
  wire.close();
} finally {
  await browser.close();
}
