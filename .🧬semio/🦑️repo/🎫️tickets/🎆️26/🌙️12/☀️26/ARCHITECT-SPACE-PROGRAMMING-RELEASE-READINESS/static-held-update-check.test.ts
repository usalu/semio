/** 🛡️ Drives the authored held-update cases through real DOM events and checks the public notice. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const owner = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🚀️boot/🛡️update/🟦️.ts";
const { installHeldUpdateNoticeV1 } = await import(pathToFileURL(resolve(owner)).href);
const fixture = await Bun.file(resolve(owner, "../🧪️tests/🔣️.json")).json() as {
  worker: string;
  registration: RegistrationOptions;
  en: string;
  de: string;
  cases: ReadonlyArray<{
    name: string;
    languages: string[];
    initial: string;
    steps: string[];
    notices: string[];
  }>;
};

for (const row of fixture.cases) test(row.name, async () => {
  const { window } = new JSDOM("<!doctype html><body></body>", { url: "https://programming.test/" });
  const expectedScript = new URL(fixture.worker, window.location.href).href;
  class Worker extends window.EventTarget {
    readonly sent: unknown[] = [];
    constructor(readonly scriptURL: string, public state: ServiceWorkerState) { super(); }
    advance(state: ServiceWorkerState) {
      this.state = state;
      this.dispatchEvent(new window.Event("statechange"));
    }
    postMessage(value: unknown) { this.sent.push(value); }
  }
  const register = new window.EventTarget() as EventTarget & {
    active: Worker | null;
    installing: Worker | null;
    waiting: Worker | null;
  };
  const supported = !["unsupported", "refused"].includes(row.initial);
  const old = new Worker(expectedScript, "activated");
  const work = new Set([old]);
  const createWorker = (state: ServiceWorkerState, url = expectedScript) => {
    const next = new Worker(url, state);
    work.add(next);
    return next;
  };
  const container = new window.EventTarget() as EventTarget & {
    controller: Worker | null;
    register: (script: string, options: RegistrationOptions) => Promise<typeof register>;
  };
  register.active = row.initial === "first" ? null : old;
  register.installing = ["first", "installing"].includes(row.initial) ? createWorker("installing") : null;
  register.waiting = row.initial === "held" ? createWorker("installed") :
    row.initial === "foreign" ? createWorker("installed", "https://programming.test/other-worker.js") : null;
  const calls: unknown[] = [];
  container.controller = register.active;
  container.register = async (script, options) => {
    calls.push([script, options]);
    if (row.initial === "refused") throw new Error("Permission denied");
    return register;
  };
  Object.defineProperties(window.navigator, {
    languages: { value: row.languages, configurable: true },
    serviceWorker: { value: row.initial === "unsupported" ? undefined : container, configurable: true },
  });

  const signal = () => container.dispatchEvent(new window.Event("controllerchange"));
  try {
    await installHeldUpdateNoticeV1(window.document, window.navigator);
    for (const [index, step] of row.steps.entries()) {
      if (step === "dismiss") window.document.querySelector<HTMLButtonElement>("#semio-held-update button")?.click();
      if (step === "discover") {
        register.installing = createWorker("installing");
        register.dispatchEvent(new window.Event("updatefound"));
      }
      if (step === "installed") {
        const installing = register.installing!;
        register.installing = null;
        register.waiting = installing;
        installing.advance("installed");
      }
      if (step === "signal") signal();
      if (step === "activated") {
        const waiting = register.waiting!;
        register.waiting = null;
        register.active = waiting;
        container.controller = waiting;
        waiting.advance("activated");
        signal();
      }
      const notice = window.document.getElementById("semio-held-update");
      const expected = row.notices[index];
      const text = notice?.hidden ? "" : notice?.textContent ?? "";
      expect([text.includes(fixture.en), text.includes(fixture.de)], step).toEqual([
        expected === "en" || expected === "both", expected === "de" || expected === "both",
      ]);
      if (expected !== "none") {
        expect(notice?.querySelector("button")?.type).toBe("button");
        expect(notice?.matches("[role=status], [aria-live]") || Boolean(notice?.querySelector("[role=status], [aria-live]"))).toBe(true);
      }
    }
    expect(calls).toEqual(row.initial === "unsupported" ? [] : [[fixture.worker, fixture.registration]]);
    if (supported) expect([...work].flatMap(worker => worker.sent)).toEqual([]);
  } finally {
    window.close();
  }
});
