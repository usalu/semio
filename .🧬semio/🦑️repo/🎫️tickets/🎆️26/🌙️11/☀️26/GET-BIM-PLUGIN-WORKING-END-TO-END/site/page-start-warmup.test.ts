import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { fetchFirst, pageScript, startPage } from "./page-start.js";
import texts from "./texts.json";
import preparationCases from "./page-start-preparation.cases.json";
import warmCases from "./page-start-cache-reuse.cases.json";
import progressBurst from "./page-start-progress-burst.cases.json";
import startupFailures from "./page-start-failure.cases.json";
import deadlineCases from "./page-start-deadline.cases.json";
import pauseCases from "./page-start-pause.cases.json";
import rejectedBodyCases from "./page-start-rejected-body.cases.json";
import expiredReleaseCases from "./page-start-expired-release.cases.json";

const file = (path: string) => ({ path, wire: 1, size: 1 });

function harness(fetch: (path: string, options: { signal: AbortSignal }) => Promise<Response>, sessionStorage?: Storage | true) {
  const box = new JSDOM("<!doctype html><main data-semio-os-ready></main>", { url: "https://site.test/" });
  let reloads = 0;
  let loads = 0;
  const window = {
    document: box.window.document,
    navigator: { languages: ["en"], serviceWorker: { controller: {}, ready: Promise.resolve(), register: async () => ({}) } },
    location: { reload() { reloads++; } },
    console: { error() {} },
    AbortController, fetch, setTimeout: (body: () => void, ms: number) => setTimeout(body, ms).unref(), clearTimeout,
    sessionStorage: sessionStorage === true ? box.window.sessionStorage : sessionStorage ?? { removeItem() {} },
  };
  return {
    window, get reloads() { return reloads; }, get loads() { return loads; },
    app: async () => { loads++; }, close: () => box.window.close(),
  };
}

async function retry(window: ReturnType<typeof harness>["window"]) {
  for (let attempt = 0; attempt < 20; attempt++) {
    const button = window.document.querySelector<HTMLButtonElement>("#semio-loading [role=alert] button");
    if (button) { button.click(); return; }
    await Bun.sleep(1);
  }
  throw Error("No startup retry control");
}

test("a temporary server failure retries the same immutable URL", async () => {
  let requests = 0;
  const page = harness(async () => ++requests === 1 ? new Response(null, { status: 503 }) : new Response("x"));
  try {
    const boot = fetchFirst(page.window, texts.page.loading, ["en"], true, [file("/core")]);
    await retry(page.window);
    expect(typeof await boot).toBe("function");
    expect(requests).toBe(2);
    expect(page.reloads).toBe(0);
  } finally { page.close(); }
});

test("an expired asset reloads without booting the obsolete page", async () => {
  const page = harness(async () => new Response(null, { status: 404 }), true);
  try {
    const inline = pageScript("/entry.js", [file("/core")]).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    const boot = run(page.window, page.app);
    await retry(page.window);
    await boot;
    expect(page.reloads).toBe(1);
    expect(page.loads).toBe(0);
  } finally { page.close(); }
});

test("retry waits for all cancelled transfers to finish unwinding", async () => {
  const activity: string[] = [];
  let a = 0;
  let b = 0;
  let finish: (() => void) | undefined;
  const page = harness(async (path, { signal }) => {
    if (path === "/a") {
      activity.push("a" + (++a));
      if (a === 1) throw Error("temporary network failure");
      return new Response("x");
    }
    activity.push("b" + (++b));
    if (b !== 1) return new Response("x");
    return new Promise<Response>((_, reject) => {
      signal.addEventListener("abort", () => {
        activity.push("b-aborting");
        finish = () => { activity.push("b-aborted"); reject(signal.reason); };
      }, { once: true });
    });
  });
  const boot = fetchFirst(page.window, texts.page.loading, ["en"], true, [file("/a"), file("/b")]);
  try {
    await retry(page.window);
    await Bun.sleep(0);
    expect(activity).toEqual(["a1", "b1", "b-aborting"]);
    expect(finish).toBeDefined();
    finish!();
    await boot;
    expect(activity).toEqual(["a1", "b1", "b-aborting", "b-aborted", "a2", "b2"]);
  } finally {
    finish?.();
    await boot.catch(() => {});
    page.close();
  }
});

test("warmup requires the controlling worker to attest the current immutable trees", async () => {
  class Channel {
    port1 = { onmessage: undefined as undefined | ((event: { data: string[] }) => void), close() {} };
    port2 = { postMessage: (data: string[]) => queueMicrotask(() => this.port1.onmessage?.({ data })), close() {} };
  }
  const tree = "/plugin.release/";
  for (const mode of ["old", "current", "replaced"]) {
    const page = harness(async () => new Response(null, { status: 204 }));
    const controller = (published: string[]) => ({
      postMessage(_message: string, [reply]: MessagePort[]) { reply.postMessage(published); },
    });
    let current = controller(mode === "current" ? [tree] : ["/plugin.old/"]);
    let replacement: undefined | (() => void);
    const document = page.window.document;
    const navigator = {
      languages: ["en"],
      serviceWorker: {
        get controller() { return current; },
        ready: Promise.resolve(),
        register: async () => ({ update: async () => {
          if (mode === "replaced") current = controller([tree]);
          replacement?.();
        } }),
        addEventListener(_name: string, changed: () => void) { replacement = changed; },
        removeEventListener() { replacement = undefined; },
      },
    };
    try {
      let warmup: boolean | undefined;
      await startPage({ ...page.window, navigator, MessageChannel: Channel }, texts.page, page.app, (_window, _copy, _languages, allowed) => {
        warmup = allowed;
      }, [tree]);
      expect(warmup).toBe(mode !== "old");
      expect(page.loads).toBe(1);
      expect(document.documentElement.hasAttribute("data-semio-store")).toBe(false);
    } finally { page.close(); }
  }
});

test("having all advertised bytes is distinct from completing a transfer", async () => {
  const starts: string[] = [];
  let rejectSibling: (() => void) | undefined;
  const page = harness(async (path, { signal }) => {
    const first = !starts.includes(path);
    starts.push(path);
    if (!first) return new Response("x");
    if (path === "/b") return new Promise<Response>((_, reject) => {
      rejectSibling = () => reject(new Error("network error"));
    });
    return new Response(new ReadableStream({
      start(controller) {
        controller.enqueue(Uint8Array.of(42));
        signal.addEventListener("abort", () => controller.error(signal.reason), { once: true });
        queueMicrotask(() => queueMicrotask(() => rejectSibling?.()));
      },
    }));
  });
  const boot = fetchFirst(page.window, texts.page.loading, ["en"], true, [file("/a"), file("/b")]);
  try {
    await retry(page.window);
    await boot;
    expect(starts).toEqual(["/a", "/b", "/a", "/b"]);
  } finally { page.close(); }
});

test("a truncated successful response is retried before the app starts", async () => {
  let requests = 0;
  const page = harness(async () => ++requests === 1 ? new Response("") : new Response("x"));
  try {
    const boot = startPage(page.window, texts.page, page.app, (window, copy, languages, kept) =>
      fetchFirst(window, copy, languages, kept, [file("/core")]));
    await retry(page.window);
    await boot;
    expect(requests).toBe(2);
    expect(page.loads).toBe(1);
    expect(page.reloads).toBe(0);
  } finally { page.close(); }
});

for (const row of deadlineCases) test(row.name, async () => {
  const page = harness(async () => new Response(null, { status: 204 }));
  const tree = "/plugin.release/";
  const deadlines = new Map<number, () => void>();
  const listeners = new Set<EventListener>();
  const events = new EventTarget();
  let nextTimer = 0, closed = 0;
  let warmup: boolean | undefined;
  class Channel {
    port1 = { onmessage: undefined as ((event: { data: string[] }) => void) | undefined, close() { closed++; } };
    port2 = { postMessage: (data: string[]) => queueMicrotask(() => this.port1.onmessage?.({ data })) };
  }
  const pending = new Promise<never>(() => {});
  const store = {
    controller: row.controlled ? { postMessage(_message: string, [reply]: MessagePort[]) {
      if (row.attests) reply.postMessage([tree]);
    } } : null,
    ready: Promise.resolve(),
    register: () => row.registrationPending ? pending : Promise.resolve({ update: async () => {} }),
    addEventListener(name: string, callback: EventListener) {
      listeners.add(callback);
      events.addEventListener(name, callback);
    },
    removeEventListener(name: string, callback: EventListener) {
      listeners.delete(callback);
      events.removeEventListener(name, callback);
    },
  };
  try {
    let complete = false;
    const boot = startPage({
      ...page.window, navigator: { languages: ["en"], serviceWorker: store }, MessageChannel: Channel,
      setTimeout(callback: () => void, delay: number) {
        const id = ++nextTimer;
        if (delay < 45000) deadlines.set(id, callback);
        return id;
      },
      clearTimeout(id: number) { deadlines.delete(id); },
    }, texts.page, page.app, (_window, _copy, _languages, allowed) => { warmup = allowed; }, [tree]).then(() => { complete = true; });
    await Bun.sleep(0);
    expect(listeners.size).toBe(row.waitingForController ? 1 : 0);
    if (!row.attests) {
      expect(deadlines.size).toBe(1);
      const [id, expire] = deadlines.entries().next().value!;
      deadlines.delete(id);
      expire();
      await Bun.sleep(0);
    }
    expect(complete).toBe(true);
    await boot;
    expect({ loads: page.loads, reloads: page.reloads, warmup, closed, deadlines: deadlines.size, listeners: listeners.size }).toEqual(row.expected);
  } finally { page.close(); }
});

for (const row of startupFailures) test(row.name, async () => {
  const page = harness(async () => new Response(null, { status: 204 }));
  let errors = 0;
  let expiry: (() => void) | undefined;
  const timers = new Map<number, () => void>();
  let nextTimer = 0;
  const window = {
    ...page.window,
    navigator: { ...page.window.navigator, languages: row.languages, serviceWorker: row.hasStore ? page.window.navigator.serviceWorker : undefined },
    console: { error() { errors++; } },
    setTimeout(callback: () => void, delay: number) {
      const id = ++nextTimer;
      timers.set(id, callback);
      if (delay === 90000) expiry = callback;
      return id;
    },
    clearTimeout(id: number) { timers.delete(id); },
  };
  const failed = async () => { throw Error("module load failed"); };
  try {
    if (row.at === "import") {
      const inline = pageScript("/entry.js").replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
      const run = new Function("window", "load", `return (async () => {${inline}})()`);
      await run(window, failed);
    } else {
      window.document.querySelector("[data-semio-os-ready]")?.remove();
      const boot = startPage(window, texts.page, page.app, () => () => {});
      await Bun.sleep(0);
      expect(expiry).toBeDefined();
      expiry!();
      await boot;
      expect(timers.size).toBe(0);
    }
    const alert = window.document.querySelector("#semio-start-failed");
    expect(alert?.getAttribute("role")).toBe("alert");
    expect(Array.from(alert?.querySelectorAll("p") ?? [], text => text.getAttribute("lang"))).toEqual(row.expected.languages);
    expect(alert?.querySelector("a")?.getAttribute("href") ?? null).toBe(row.expected.saved);
    const button = alert?.querySelector("button");
    expect(button?.getAttribute("type")).toBe("button");
    expect(window.document.activeElement).toBe(button!);
    expect(errors).toBe(1);
    expect(page.reloads).toBe(0);
    button?.click();
    expect(page.reloads).toBe(1);
  } finally { page.close(); }
});

test("a pending imported module cannot leave the packaged page stuck on the starting panel", async () => {
  const page = harness(async () => new Response("x"));
  const timers = new Map<number, { callback: () => void; delay: number }>();
  let nextTimer = 0;
  let completed = false, importBegan = false;
  const window = {
    ...page.window,
    setTimeout(callback: () => void, delay: number) {
      const id = ++nextTimer;
      timers.set(id, { callback, delay });
      return id;
    },
    clearTimeout(id: number) { timers.delete(id); },
  };
  window.document.querySelector("[data-semio-os-ready]")?.remove();
  try {
    const inline = pageScript("/entry.js", [file("/core")]).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    const boot = run(window, () => { importBegan = true; return new Promise(() => {}); }).then(() => { completed = true; });
    await Bun.sleep(0);
    expect(importBegan).toBe(true);
    expect(window.document.querySelector("#semio-loading")).not.toBeNull();
    const deadline = [...timers].find(([, timer]) => timer.delay === 90000);
    expect(deadline).toBeDefined();
    timers.delete(deadline![0]);
    deadline![1].callback();
    await Bun.sleep(0);
    expect(completed).toBe(true);
    await boot;
    expect(window.document.querySelector("#semio-loading")).toBeNull();
    expect(window.document.querySelector("#semio-start-failed")).not.toBeNull();
    expect(timers.size).toBe(0);
  } finally { page.close(); }
});

test("chunk bursts coalesce progress and keep one inactivity timer per transfer", async () => {
  const values: number[] = [];
  const frames = new Map<number, () => void>();
  const timers = new Map<number, () => void>();
  let next = 0, stallChecks = 0, source: ReadableStreamDefaultController<Uint8Array> | undefined;
  const unit = Uint8Array.of(42);
  const page = harness(async () => new Response(new ReadableStream({
    start(controller) {
      source = controller;
      for (let i = 0; i < progressBurst.beforeFrameChunks; i++) controller.enqueue(unit);
    },
  })));
  const create = page.window.document.createElement.bind(page.window.document);
  page.window.document.createElement = ((tag: string) => {
    const element = create(tag);
    const set = element.setAttribute.bind(element);
    element.setAttribute = (name, value) => {
      if (name === "aria-valuenow") values.push(Number(value));
      set(name, value);
    };
    return element;
  }) as typeof page.window.document.createElement;
  const window = {
    ...page.window,
    requestAnimationFrame(callback: () => void) { const id = ++next; frames.set(id, callback); return id; },
    cancelAnimationFrame(id: number) { frames.delete(id); },
    setTimeout(callback: () => void) { stallChecks++; const id = ++next; timers.set(id, callback); return id; },
    clearTimeout(id: number) { timers.delete(id); },
  };
  const boot = fetchFirst(window, texts.page.loading, ["en", "de"], true, [progressBurst.file]);
  try {
    await Bun.sleep(0);
    expect(values).toEqual(progressBurst.beforeFrameValues);
    expect(frames.size).toBe(1);
    const [frame, paint] = frames.entries().next().value!;
    frames.delete(frame);
    paint();
    expect(values).toEqual(progressBurst.afterFrameValues);
    for (let i = progressBurst.beforeFrameChunks; i < progressBurst.file.size; i++) source!.enqueue(unit);
    source!.close();
    await boot;
    expect(values).toEqual(progressBurst.finalValues);
    expect(frames.size).toBe(0);
    expect(timers.size).toBe(0);
    expect(stallChecks).toBe(progressBurst.stallChecks);
  } finally { page.close(); }
});

test("the inactivity timer follows the last chunk and aborts a genuinely stalled stream", async () => {
  const timers = new Map<number, { callback: () => void; delay: number }>();
  let time = 0, next = 0, requests = 0, aborted = false;
  let source: ReadableStreamDefaultController<Uint8Array> | undefined;
  const page = harness(async (_path, { signal }) => {
    if (++requests > 1) return new Response("xx");
    return new Response(new ReadableStream({
      start(controller) {
        source = controller;
        signal.addEventListener("abort", () => { aborted = true; controller.error(signal.reason); }, { once: true });
      },
    }));
  });
  const window = {
    ...page.window, performance: { now: () => time },
    setTimeout(callback: () => void, delay: number) { const id = ++next; timers.set(id, { callback, delay }); return id; },
    clearTimeout(id: number) { timers.delete(id); },
  };
  const expire = () => {
    const [id, timer] = timers.entries().next().value!;
    timers.delete(id);
    timer.callback();
  };
  const boot = fetchFirst(window, texts.page.loading, ["en"], true, [{ path: "/core", wire: 2, size: 2 }], 30);
  try {
    await Bun.sleep(0);
    time = 25;
    source!.enqueue(Uint8Array.of(42));
    await Bun.sleep(0);
    time = 30;
    expire();
    expect(aborted).toBe(false);
    expect([...timers.values()].map(timer => timer.delay)).toEqual([25]);
    time = 55;
    expire();
    expect(aborted).toBe(true);
    await retry(window);
    await boot;
    expect(requests).toBe(2);
    expect(timers.size).toBe(0);
  } finally { page.close(); }
});

test("warm startup skips downloading a controller-verified cache and rechecks ownership", async () => {
  for (const variant of warmCases) {
    const transfers:string[] = [];
    let requests = 0;
    const page = harness(async path => { transfers.push(path); return new Response("x"); });
    let current: object;
    class Channel {
      port1 = { onmessage: undefined as ((event: { data: string[] }) => void) | undefined, close() {} };
      port2 = { postMessage: (data: string[]) => queueMicrotask(() => this.port1.onmessage?.({ data })) };
    }
    const controller = { postMessage(message: { kind: string; files: unknown }, [reply]: MessagePort[]) {
      expect(message).toEqual({kind:"semio.release-cache",files:[{path:"/core",size:1},{path:"/chunk",size:1}]});
      requests++;
      if (variant.replaced) current = {};
      if (!variant.silent) reply.postMessage(variant.reply);
    } };
    current = controller;
    const window = { ...page.window, MessageChannel: Channel, navigator: { languages:["en"], serviceWorker:{get controller(){return current;}} },
      setTimeout(body:()=>void,delay:number){
        if(delay===350&&variant.silent)queueMicrotask(body);
        if(delay!==350)return page.window.setTimeout(body,delay);
      } };
    try {
      const loaded = await fetchFirst(window, texts.page.loading, ["en"], true, [file("/core"),file("/chunk")], 30000, controller);
      expect(typeof loaded).toBe("function");
      expect({requests,transfers}, variant.name).toEqual({requests:1,transfers:variant.transfers});
    } finally { page.close(); }
  }
});

test("the emitted startup imports immediately after the same worker affirms cached assets", async () => {
  let transfers = 0, closures = 0;
  const messages: unknown[] = [];
  const page = harness(async () => { transfers++; return new Response("x"); });
  class Channel {
    port1 = { onmessage: undefined as ((event: { data: unknown }) => void) | undefined, close() { closures++; } };
    port2 = { postMessage: (data: unknown) => queueMicrotask(() => this.port1.onmessage?.({ data })) };
  }
  const controller = { postMessage(message: unknown, [reply]: MessagePort[]) {
    messages.push(message);
    reply.postMessage(message === "semio.release" ? ["/v1/"] : ["/v1/core"]);
  } };
  const window = {
    ...page.window, MessageChannel: Channel,
    navigator: { languages:["en"], serviceWorker:{...page.window.navigator.serviceWorker, controller} },
  };
  try {
    const core = file("/v1/core");
    const inline = pageScript("/v1/entry.js", [core], ["/v1/"]).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    await run(window, page.app);
    expect(page.loads).toBe(1);
    expect(messages).toEqual(["semio.release",{kind:"semio.release-cache",files:[{path:core.path,size:core.size}]}]);
    expect(transfers).toBe(0);
    expect(closures).toBe(2);
  } finally { page.close(); }
});

for (const row of preparationCases) test(row.name, async () => {
  const page = harness(async () => new Response(null, { status: 204 }));
  let finishRegistration!: () => void;
  let entered = false, controlled = false, finishLoad!: () => void;
  const store = {
    ...page.window.navigator.serviceWorker,
    get controller() { return controlled ? page.window.navigator.serviceWorker.controller : null; },
    register: () => new Promise(resolve => { finishRegistration = () => { controlled = true; resolve({}); }; }),
  };
  const window = {...page.window,navigator:{languages:row.languages,serviceWorker:store}};
  window.document.body.style.visibility = "hidden";
  const load = () => { entered = true; return new Promise<void>(resolve => { finishLoad = resolve; }); };
  try {
    const inline = pageScript("/entry.js").replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    const boot = run(window,load);
    await Bun.sleep(0);
    const preparation = window.document.querySelector("#semio-preparing");
    expect(preparation?.getAttribute("role")).toBe("status");
    expect(window.document.defaultView!.getComputedStyle(preparation!).visibility).toBe("visible");
    expect(Array.from(preparation?.querySelectorAll("[lang]") ?? [], text => [text.getAttribute("lang"),text.textContent])).toEqual(row.expected);
    expect(entered).toBe(false);
    finishRegistration();
    await Bun.sleep(0);
    expect(entered).toBe(true);
    expect(window.document.querySelector("#semio-preparing")).toBe(preparation);
    finishLoad();
    await boot;
    expect(window.document.querySelector("#semio-preparing")).toBeNull();
  } finally { page.close(); }
});

test("repeated missing assets from the same release expose saved models", async () => {
  for (const row of expiredReleaseCases) {
    const first = harness(async () => new Response(null, { status: row.firstCode }), true);
    const firstFolder = row.first.slice(0, row.first.lastIndexOf("/"));
    const firstFiles = [file(firstFolder + "/core"), file(firstFolder + "/chunk")];
    const secondFolder = row.second.slice(0, row.second.lastIndexOf("/"));
    const secondFiles = [file(secondFolder + "/chunk"), file(secondFolder + "/core")];
    const second = harness(async path => path === row.second ? new Response(null, { status: row.secondCode }) : new Response("x"), first.window.sessionStorage as Storage);
    first.window.navigator.languages = second.window.navigator.languages = [row.locale];
    const start = (page: typeof first, files: ReturnType<typeof file>[]) => {
      const inline = pageScript("/entry.js", files).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
      const run = new Function("window", "load", `return (async () => {${inline}})()`);
      return run(page.window, page.app);
    };
    try {
      const firstBoot = start(first, firstFiles);
      await retry(first.window);
      await firstBoot;
      expect(first.reloads).toBe(1);
      expect(first.loads).toBe(0);
      const secondBoot = start(second, secondFiles);
      if (row.refreshSecond) await retry(second.window);
      const result = await Promise.race([secondBoot.then(() => "ready"), Bun.sleep(200).then(() => "waiting")]);
      expect(result).toBe("ready");
      expect(second.reloads).toBe(row.refreshSecond ? 1 : 0);
      expect(second.loads).toBe(0);
      if (!row.refreshSecond) {
        const alert = second.window.document.querySelector("#semio-start-failed");
        expect(alert?.getAttribute("role")).toBe("alert");
        const saved = alert?.querySelector("a");
        expect(saved?.getAttribute("href")).toBe("/semio-documents");
        expect(saved?.textContent).toBe(row.saved);
        expect(second.window.document.querySelector("#semio-loading")).toBeNull();
      }
    } finally { second.close(); first.close(); }
  }
});

test("a successful download of the same release restores a later refresh attempt", async () => {
  let available = false;
  const page = harness(async () => available ? new Response("x") : new Response(null, { status: 404 }), true);
  const files = [file("/release/core")];
  const boot = () => fetchFirst(page.window, texts.page.loading, ["en"], true, files);
  try {
    let run = boot();
    await retry(page.window);
    expect(await run).toBeNull();
    page.window.document.getElementById("semio-loading")?.remove();
    available = true;
    const finish = await boot();
    expect(typeof finish).toBe("function");
    finish?.();
    available = false;
    run = boot();
    await retry(page.window);
    expect(await run).toBeNull();
    expect(page.reloads).toBe(2);
  } finally { page.close(); }
});

for (const row of rejectedBodyCases) test(row.name, async () => {
  const stream = new ReadableStream<Uint8Array>();
  const [unread, retained] = stream.tee();
  let requests = 0;
  let cancelling: Promise<void> | undefined;
  let settled = false;
  const cancel = unread.cancel.bind(unread);
  unread.cancel = () => {
    cancelling = cancel().finally(() => { settled = true; });
    return cancelling;
  };
  const page = harness(async () => ++requests === 1 ? new Response(unread, { status: row.status }) : new Response("x"), true);
  try {
    const inline = pageScript("/entry.js", [file("/core")]).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    const boot = run(page.window, page.app);
    await retry(page.window);
    expect(cancelling).toBeInstanceOf(Promise);
    expect(settled).toBe(false);
    expect(await Promise.race([boot.then(() => "ready"), Bun.sleep(200).then(() => "waiting")])).toBe("ready");
    expect([page.reloads, page.loads]).toEqual([row.refreshes, row.loads]);
    expect(settled).toBe(false);
  } finally {
    await Promise.all([unread.cancel(), retained.cancel()]);
    page.close();
  }
});

for (const row of pauseCases) test(row.name, async () => {
  const requests: string[] = [];
  const firstSlow = Promise.withResolvers<void>();
  const resumedDownload = Promise.withResolvers<Response>();
  let aborted = 0;
  let errors = 0;
  const page = harness(async (path, { signal }) => {
    requests.push(path);
    if (path !== "/pending") return new Response("x");
    if (requests.filter(request => request === path).length > 1) return resumedDownload.promise;
    firstSlow.resolve();
    return new Promise<Response>((_, reject) => {
      signal.addEventListener("abort", () => { aborted++; reject(signal.reason); }, { once: true });
    });
  });
  page.window.navigator.languages = [row.language];
  page.window.console.error = () => { errors++; };
  try {
    const inline = pageScript("/entry.js", [file("/saved"), file("/pending")]).replace(/^<script type="module">|<\/script>$/gu, "").replace("import(", "load(");
    const run = new Function("window", "load", `return (async () => {${inline}})()`);
    const boot = run(page.window, page.app);
    await firstSlow.promise;
    const bar = page.window.document.querySelector("[role=progressbar]");
    for (let attempt = 0; bar?.getAttribute("aria-valuenow") !== "50" && attempt < 50; attempt++) await Bun.sleep(1);
    expect(bar?.getAttribute("aria-valuenow")).toBe("50");
    const pause = page.window.document.querySelector<HTMLButtonElement>("#semio-download-pause");
    expect(pause?.textContent).toBe(row.pause);
    pause!.click();
    await Bun.sleep(0);
    expect(aborted).toBe(1);
    expect(page.loads).toBe(0);
    expect(errors).toBe(0);
    const message = page.window.document.querySelector("#semio-loading [role=status]");
    const resume = message?.querySelector("button");
    expect(message?.querySelector(`[lang=${row.language}]`)?.textContent).toBe(row.paused);
    expect(resume?.textContent).toBe(row.resume);
    expect(page.window.document.activeElement === resume).toBe(true);
    expect(requests).toEqual(["/saved", "/pending"]);
    resume!.click();
    await Bun.sleep(0);
    const resumedPause = page.window.document.querySelector("#semio-download-pause");
    expect(resumedPause).not.toBeNull();
    expect(page.window.document.activeElement === resumedPause).toBe(true);
    resumedDownload.resolve(new Response("x"));
    expect(await Promise.race([boot.then(() => "ready"), Bun.sleep(200).then(() => "waiting")])).toBe("ready");
    expect(requests).toEqual(["/saved", "/pending", "/pending"]);
    expect(page.loads).toBe(1);
    expect(page.window.document.querySelector("#semio-loading")).toBeNull();
  } finally { page.close(); }
});
