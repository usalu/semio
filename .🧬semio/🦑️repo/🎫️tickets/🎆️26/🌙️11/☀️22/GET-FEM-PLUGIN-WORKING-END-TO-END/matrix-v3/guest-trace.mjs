import { writeFileSync } from "node:fs";

export async function activateGuestTrace(page) {
  await page.addInitScript(() => {
    globalThis.__semioGuestTrace = true;
    globalThis.__femProbeActors = new Set();
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...args) {
      if (message?.kind === "activate") globalThis.__femProbeActors.add(message.actorId);
      return Reflect.apply(send, this, [message, ...args]);
    };
  });
}

export async function writeGuestTrace(page, path) {
  const trace = await page.evaluate(async () => {
    const actors = [...(globalThis.__femProbeActors ?? [])];
    const take = globalThis.__semioGuestTraceTake;
    const calls = typeof take === "function" ? await Promise.race([
      Promise.all(actors.filter(id => typeof id === "string" && id.includes("fem")).map(id => take(id))),
      new Promise(resolve => setTimeout(() => resolve(null), 8000)),
    ]) : null;
    return JSON.stringify({ actors, recorder: typeof take, calls }, (_, value) => typeof value === "bigint" ? value.toString() : value);
  });
  writeFileSync(path, trace);
}
