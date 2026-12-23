/** 🌐️ The worker's outbox, ack and restore code in headless Chromium against its IndexedDB and Web Locks: reload, a crashed
 * tab, two tabs, a quota override and the added time per edit. A routed page stands in for the server and the hub's submit law
 * runs here. Run from the repository root with `bun <this file>`. */
import { chromium, type Page } from "playwright";
import { resolve } from "node:path";

const worker = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker");
const harness = `${worker}/📮️hub-outbox/🧪️tests/🧰️harness/🟦️.ts`;
const generated = resolve(import.meta.dir, "🗑️generated", "durable-outbox");
const { authorityBody, hubSubmit } = await import(harness);
type Operation = { id: string; content: string; dependencies: string[] };

const built = await Bun.build({
  entrypoints: [harness],
  target: "browser",
  format: "esm",
  plugins: [
    {
      name: "no-node",
      setup(build) {
        build.onResolve({ filter: /^node:|\?url$/ }, (args) => ({ path: args.path, namespace: "stub" }));
        build.onLoad({ filter: /.*/, namespace: "stub" }, () => ({ contents: "export default ''; export const fileURLToPath = String, pathToFileURL = String, readFileSync = String, join = String, dirname = String, resolve = String, createHash = String, existsSync = String, readFile = String, sep = String, relative = String, isAbsolute = String, readdirSync = String;", loader: "js" }));
      },
    },
  ],
});
if (!built.success) throw new AggregateError(built.logs);
const code = `globalThis.__promiseAll = (values) => Promise.all(values);\n${await built.outputs[0]!.text()}`;

const launch = async (profile: string) => {
  const context = await chromium.launchPersistentContext(`${generated}/${profile}`);
  await context.route("https://outbox.test/**", (route) => {
    const url = route.request().url();
    if (url.endsWith("/harness.js")) return route.fulfill({ contentType: "text/javascript", body: code });
    if (url.endsWith("/auth/sessions/me")) return route.fulfill({ contentType: "application/json", body: authorityBody("user-one") });
    return route.fulfill({ contentType: "text/html", body: "<!doctype html><title>outbox</title>" });
  });
  return context;
};
const context = await launch("main");

const load = async (page: Page) => {
  await page.evaluate(async () => {
    const api = await import(`${location.origin}/harness.js`);
    api.signIn();
    Object.assign(window, { api, tab: undefined });
  });
};
const open = async (online = true) => {
  const page = await context.newPage();
  page.on("pageerror", (error) => console.log("page error", error.message));
  await page.goto("https://outbox.test/");
  await load(page);
  await connect(page, online);
  return page;
};
const connect = (page: Page, online: boolean) =>
  page.evaluate(async (online) => {
    const scope = window as any;
    scope.tab = scope.api.openTab();
    await scope.tab.online();
    if (!online) scope.tab.state.socket = null;
  }, online);
const edit = (page: Page, id: string, ...dependencies: string[]) =>
  page.evaluate(async ([id, dependencies]) => {
    const scope = window as any;
    scope.tab.edit(id, dependencies);
    await scope.tab.settled();
  }, [id, dependencies] as const);
const stored = (page: Page): Promise<string[]> =>
  page.evaluate(
    () =>
      new Promise<string[]>((done) => {
        const opening = indexedDB.open("semio-outbox");
        opening.onsuccess = () => {
          const reading = opening.result.transaction("entries").objectStore("entries").getAll();
          reading.onsuccess = () => {
            opening.result.close();
            done(reading.result.map((row) => row.id));
          };
        };
      }),
  );
const inFlight = (page: Page): Promise<Operation[]> => page.evaluate(() => (window as any).tab.inFlight());
const drain = async (page: Page, log: Operation[]) => {
  const sends: string[] = [];
  for (let batch = await inFlight(page); batch.length; batch = await inFlight(page)) {
    if (!hubSubmit(log, batch)) throw new Error(`hub refused ${batch.map((row) => row.id)}`);
    sends.push(...batch.map((row) => row.id));
    await page.evaluate(async () => {
      const scope = window as any;
      await scope.tab.acknowledge();
      await scope.tab.settled();
    });
  }
  return sends;
};
const crash = async (page: Page) => {
  const session = await context.newCDPSession(page);
  const crashed = new Promise((done) => page.once("crash", done));
  void session.send("Page.crash").catch(() => undefined);
  await crashed;
  await page.close();
};
const reconnect = async (page: Page) => {
  await page.evaluate(async () => {
    const scope = window as any;
    scope.tab.state.socket = null;
    await scope.tab.online();
  });
};

let failed = 0;
const check = (name: string, actual: unknown, expected: unknown) => {
  const same = JSON.stringify(actual) === JSON.stringify(expected);
  failed += same ? 0 : 1;
  console.log(same ? "pass" : `FAIL ${JSON.stringify(actual)} != ${JSON.stringify(expected)}`, name);
};

{
  const log: Operation[] = [], page = await open(false);
  await edit(page, "e1");
  await edit(page, "e2", "e1");
  await page.reload();
  await load(page);
  await connect(page, true);
  check("reload: sent again in order, once", [await drain(page, log), log.map((row) => row.id), await stored(page)], [["e1", "e2"], ["e1", "e2"], []]);
  await page.close();
}
{
  const log: Operation[] = [], page = await open(true);
  await edit(page, "k1");
  hubSubmit(log, await inFlight(page));
  await edit(page, "k2", "k1");
  await crash(page);
  const next = await open(true);
  check("crashed tab: the committed edit is applied once, the other follows", [await drain(next, log), log.map((row) => row.id), await stored(next)], [["k1", "k2"], ["k1", "k2"], []]);
  await next.close();
}
{
  const log: Operation[] = [], first = await open(true), second = await open(true);
  await edit(first, "a1");
  await edit(second, "b1");
  await reconnect(second);
  check("two tabs: a live tab's edit is not taken", (await inFlight(second)).map((row) => row.id), ["b1"]);
  check("two tabs: each sends its own once", [await drain(first, log), await drain(second, log), await stored(first)], [["a1"], ["b1"], []]);
  await edit(first, "a2");
  await edit(second, "b2");
  await crash(first);
  await reconnect(second);
  check("two tabs: the survivor sends the crashed tab's edit and its own", [(await drain(second, log)).sort(), log.map((row) => row.id).sort(), await stored(second)], [["a2", "b2"], ["a1", "a2", "b1", "b2"], []]);
  await second.close();
}

{
  const first = await open(false);
  await edit(first, "m1");
  await first.evaluate(async () => {
    const { tab } = window as any;
    await tab.importOriginal("half", 200_000, 3);
  });
  await crash(first);
  const second = await open(false);
  check("import cut off halfway: nothing of it is stored", await stored(second), ["m1"]);
  const parts = await second.evaluate(async () => {
    const { tab } = window as any;
    await tab.online(false);
    const parts = await tab.importOriginal("whole", 200_000);
    await tab.settled();
    return parts;
  });
  await crash(second);
  const third = await open(true);
  const log: Operation[] = [];
  check("import: waits behind the edit made before it", [await third.evaluate(() => (window as any).tab.atomicFlight() ?? null), await third.evaluate(() => (window as any).tab.restoredAtomicParts())], [null, parts]);
  await drain(third, log);
  const sent = await third.evaluate(async () => {
    const { tab } = window as any;
    const flight = tab.atomicFlight();
    tab.answerAtomic();
    await tab.settled();
    return flight?.parts;
  });
  check("import: sent whole after a crash, then removed", [log.map((row) => row.id), sent, await stored(third)], [["m1"], parts, []]);
  await third.close();
}

const time = async (bytes: number, durable: boolean) => {
  const page = await open(false);
  const result = await page.evaluate(async ([bytes, durable]) => {
    const scope = window as any;
    const tab = durable ? scope.tab : scope.api.openTab("unbound");
    const blocking: number[] = [], committed: number[] = [];
    for (let at = 0; at < 100; at++) {
      const started = performance.now();
      blocking.push(tab.edit(`${bytes}-${durable}-${at}`, [], bytes));
      await tab.settled();
      committed.push(performance.now() - started);
    }
    const median = (values: number[]) => Number(values.sort((left, right) => left - right)[50]!.toFixed(2));
    const worst = (values: number[]) => Number(values[95]!.toFixed(2));
    return { blockingMedianMs: median(blocking), blockingP95Ms: worst(blocking), durableMedianMs: median(committed), durableP95Ms: worst(committed) };
  }, [bytes, durable] as const);
  await page.evaluate(async () => (indexedDB.deleteDatabase("semio-outbox"), undefined));
  await page.close();
  return result;
};
for (const bytes of [5_000, 200_000]) {
  console.log(`time ${bytes} B without disk`, JSON.stringify(await time(bytes, false)));
  console.log(`time ${bytes} B with disk   `, JSON.stringify(await time(bytes, true)));
}

await context.close();

{
  const small = await launch("quota");
  const page = await small.newPage();
  const session = await small.newCDPSession(page);
  await session.send("Storage.overrideQuotaForOrigin", { origin: "https://outbox.test", quotaSize: 3 * 1024 * 1024 });
  await page.goto("https://outbox.test/");
  await load(page);
  await connect(page, false);
  await page.evaluate(async () => {
    const { tab } = window as any;
    tab.edit("full", [], 4 * 1024 * 1024);
    await tab.settled();
  });
  console.log("quota: stored on disk", JSON.stringify(await stored(page)));
  const result = await page.evaluate(() => {
    const { tab } = window as any;
    return [tab.notices.at(-1), tab.state.outbox.map((envelope: { id: string }) => envelope.id)];
  });
  check("quota: the user is told and the edit is kept", result, ["edit-not-stored", ["full"]]);
  await small.close();
}

process.exit(failed ? 1 : 0);
