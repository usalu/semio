import { strict as assert } from "node:assert";
import type { Page, Worker } from "playwright";

export const shootingWorkerFailure = "Shooting recovery fixture worker failure";

/** 🖼️ Exports the current drawing through the visible application menu. */
export async function exportDrawing(page: Page, step = "export drawing") {
  await page.evaluate(() => {
    const state = (window as unknown as { __semioRecoveryWorkers?: WorkerObservationV1 }).__semioRecoveryWorkers;
    if (state) state.exportTrace = [];
  });
  try {
    await page.getByRole("menuitem", { name: "File", exact: true }).click();
    const [download] = await Promise.all([
      page.waitForEvent("download", { timeout: 30000 }),
      page.getByRole("menuitem", { name: "Export Active Shot", exact: true }).click(),
    ]);
    const stream = await download.createReadStream();
    assert(stream, "SVG export has no readable bytes");
    const chunks: Buffer[] = [];
    for await (const chunk of stream) chunks.push(Buffer.from(chunk));
    const source = Buffer.concat(chunks).toString("utf8");
    assert(/<svg\b/u.test(source) && /<(?:path|line|polyline|polygon|ellipse|rect)\b/u.test(source), "Exported drawing has no SVG geometry");
    return source;
  } catch (cause) {
    const proof = await page.evaluate(() => {
      const image = document.querySelector(".semio-icon-render-host img");
      const state = (window as unknown as { __semioRecoveryWorkers?: WorkerObservationV1 }).__semioRecoveryWorkers;
      return { instance: image?.closest("[data-surface-session-instance-id]")?.getAttribute("data-surface-session-instance-id"),
        focus: document.activeElement?.id,
        overlays: [...document.querySelectorAll('[role="alert"], [role="status"], [role="dialog"]')].map(e => e.textContent?.trim().slice(0, 130)).filter(Boolean).slice(-12),
        trace: state?.exportTrace };
    }).catch(() => null);
    throw new Error(`${step} failed: ${JSON.stringify(proof)}`, { cause });
  } finally {
    await page.evaluate(() => {
      const state = (window as unknown as { __semioRecoveryWorkers?: WorkerObservationV1 }).__semioRecoveryWorkers;
      if (state) delete state.exportTrace;
    }).catch(() => undefined);
  }
}

type WorkerRouteV1 = { actor: string; generation: string; instance: string; shooting: boolean };
type WorkerObservationV1 = { markers: Record<string, WorkerRouteV1[]>; exportTrace?: unknown[] };

/** 🧭️ Records actual actor, core and instance-open routing for each shard. */
export function observeShootingWorkersV1() {
  const state: WorkerObservationV1 = { markers: {} };
  (window as unknown as { __semioRecoveryWorkers: WorkerObservationV1 }).__semioRecoveryWorkers = state;
  const trace = (value: unknown) => {
    if (!state.exportTrace) return;
    state.exportTrace.push(value);
    if (state.exportTrace.length > 60) state.exportTrace.shift();
  };
  const messages = (direction: string, instance: string | undefined, data: any) => {
    if (!state.exportTrace || typeof data?.kind !== "string") return;
    trace({ direction, instance, kind: data.kind, actor: data.actorId == null ? undefined : String(data.actorId), generation: data.activationGeneration == null ? undefined : String(data.activationGeneration),
      turns: Array.isArray(data.events) ? data.events.map((event: any) => event?.kind) : undefined });
  };
  if (typeof HTMLAnchorElement !== "undefined") {
    const click = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () {
      if (this.download) trace({ anchor: this.download });
      return click.call(this);
    };
    document.addEventListener("click", event => {
      const target = event.target instanceof Element ? event.target.closest('[role="menuitem"]') : null;
      if (target) trace({ click: target.getAttribute("aria-label") ?? target.textContent?.trim(), id: target.id, trusted: event.isTrusted });
    }, true);
  }
  const NativeWorker = window.Worker;
  window.Worker = class extends NativeWorker {
    constructor(url: string | URL, options?: WorkerOptions) {
      super(url, options);
      const cores = new Set<string>();
      const shard = options?.name;
      const instances = new Map<string, { actor: string; generation: string; instance: string }>();
      const key = (actor: unknown, generation: unknown) => `${String(actor)}:${String(generation)}`;
      const post = this.postMessage.bind(this);
      this.postMessage = ((message: any, transfer?: any) => {
        messages("out", shard, message);
        if (message?.kind === "turn" && Array.isArray(message.events)) {
          for (const event of message.events) {
            if (event?.kind === "instance-open" && event.payload?.instance !== undefined) {
              const actor = String(message.actorId), generation = String(message.activationGeneration), instance = String(event.payload.instance);
              instances.set(`${key(actor, generation)}:${instance}`, { actor, generation, instance });
            }
          }
        }
        if (transfer === undefined) post(message); else post(message, transfer);
      }) as typeof this.postMessage;
      this.addEventListener("message", event => {
        const data = event.data;
        messages("in", shard, data);
        if (data?.kind === "core-module" && typeof data.url === "string" && new URL(data.url, location.href).pathname.split("/").at(-1)?.startsWith("semio_hub_shooting_component.core.wasm")) cores.add(key(data.actorId, data.activationGeneration));
        if (data?.kind === "semio-recovery-fixture-marker" && typeof data.token === "string") {
          state.markers[data.token] = [...instances.values()].map(route => ({ ...route, shooting: cores.has(key(route.actor, route.generation)) }));
          event.stopImmediatePropagation();
        }
      });
    }
  };
}

/** 🔍️ Selects the shard owning the instance shown by the actual Shooting preview. */
export async function findShootingWorker(page: Page): Promise<Worker> {
  const observed = await page.evaluate(() => Boolean((window as unknown as { __semioRecoveryWorkers?: WorkerObservationV1 }).__semioRecoveryWorkers));
  if (!observed) {
    const owners = await Promise.all(page.workers().map(async worker => ({ worker, ownsShooting: await worker.evaluate(() => {
      const scope = globalThis as unknown as { name?: string; location: Location };
      return scope.name?.startsWith("semio-packed:") && performance.getEntriesByType("resource").some(entry => new URL(entry.name, scope.location.href).pathname.split("/").at(-1)?.startsWith("semio_hub_shooting_component.core.wasm"));
    }) })));
    const matches = owners.filter(item => item.ownsShooting);
    assert.equal(matches.length, 1, "Expected one live shard that loaded the Shooting component");
    return matches[0]!.worker;
  }
  const deadline = Date.now() + 30000;
  while (Date.now() < deadline) {
    const instance = await page.locator(".semio-icon-render-host img").first().evaluate(element => element.closest<HTMLElement>("[data-surface-session-instance-id]")?.dataset.surfaceSessionInstanceId);
    if (!instance) { await page.waitForTimeout(100); continue; }
    const candidates = await Promise.all(page.workers().map(async worker => {
      const token = crypto.randomUUID();
      try {
        await worker.evaluate(value => self.postMessage({ kind: "semio-recovery-fixture-marker", token: value }), token);
        await page.waitForFunction(value => Object.hasOwn((window as unknown as { __semioRecoveryWorkers?: WorkerObservationV1 }).__semioRecoveryWorkers?.markers ?? {}, value), token, { timeout: 1000 });
        const routes = await page.evaluate(value => (window as unknown as { __semioRecoveryWorkers: WorkerObservationV1 }).__semioRecoveryWorkers.markers[value], token);
        return routes?.some(route => route.shooting && route.instance === instance) ? worker : null;
      } catch { return null; }
    }));
    const matches = candidates.filter((worker): worker is Worker => worker !== null);
    assert(matches.length <= 1, `Multiple shards claim the visible Shooting instance ${instance}`);
    if (matches.length === 1) return matches[0]!;
    await page.waitForTimeout(100);
  }
  throw new Error("Timed out waiting for the shard owning the visible Shooting instance");
}

/** 💥️ Exercises the worker's real error handler and waits for a new worker. */
export async function replaceShootingWorker(page: Page, worker: Worker) {
  const replacement = page.waitForEvent("worker", { predicate: created => created.url() === worker.url(), timeout: 30000 });
  await Promise.all([crashShootingWorker(worker), replacement]);
}

/** 🧨️ Triggers and observes the failure without assuming the program will restart. */
export async function crashShootingWorker(worker: Worker) {
  const gone = worker.waitForEvent("close", { timeout: 30000 });
  await worker.evaluate(message => { setTimeout(() => { throw new Error(message); }, 0); }, shootingWorkerFailure);
  await gone;
}
