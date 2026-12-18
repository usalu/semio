import { writeFileSync } from "node:fs";
import type { Page } from "playwright";

type JobTransportRecord = {
  at: number;
  actor: string;
  kind: string;
  request: string;
  job?: string;
  detail?: string;
};

declare global {
  var femJobTransport: JobTransportRecord[] | undefined;
}

export async function activateJobTransport(page: Page) {
  await page.addInitScript(() => {
    const records: JobTransportRecord[] = [];
    globalThis.femJobTransport = records;
    const watched = new WeakSet<Worker>();
    const requests = new Map<string, JobTransportRecord>();
    const record = (entry: JobTransportRecord) => {
      if (records.length === 8192) records.splice(0, 2048);
      records.push(entry);
    };
    const time = () => performance.timeOrigin + performance.now();
    const send = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (message, ...args) {
      if (typeof message?.actorId === "string" && message.actorId.includes("fem")) {
        if (!watched.has(this)) {
          watched.add(this);
          this.addEventListener("message", ({ data }) => {
            if (data?.kind !== "result") return;
            const pending = requests.get(data.requestId);
            if (!pending) return;
            requests.delete(data.requestId);
            const result = Array.isArray(data.value) ? data.value.at(-1) : data.value;
            const detail = data.ok ? (result?.status ?? "ok") : (data.fault?.code ?? data.error ?? "refused");
            record({ ...pending, at: time(), kind: pending.kind + "/reply", detail });
          });
        }
        const request = message.requestId;
        const actor = message.actorId;
        if (message.kind === "startJob" || message.kind === "stepJob" || message.kind === "cancelJob") {
          const entry = { at: time(), actor, kind: message.kind, request, job: String(message.job), detail: message.jobKind };
          requests.set(request, entry);
          record(entry);
        }
        if (message.kind === "turn") {
          for (const event of message.events ?? []) {
            if (event.kind !== "job-completed" && event.kind !== "job-progress") continue;
            const entry = { at: time(), actor, kind: event.kind, request, job: String(event.payload.job), detail: event.payload.outcome?.tag };
            requests.set(request, entry);
            record(entry);
          }
        }
      }
      return Reflect.apply(send, this, [message, ...args]);
    };
  });
}

export async function writeJobTransport(page: Page, path: string) {
  const records = await page.evaluate(() => globalThis.femJobTransport ?? []);
  writeFileSync(path, JSON.stringify(records, null, 2));
}
