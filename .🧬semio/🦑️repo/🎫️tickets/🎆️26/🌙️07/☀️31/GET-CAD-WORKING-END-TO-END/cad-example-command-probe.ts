import { assert, boot, cad, names, observeArchiveLoads, panelNames, readArchiveLoads, runJourneys, session, type Browser } from "./journey-kit.ts";

type Trace = { kind: string; exampleId?: string; outcome?: string; started?: boolean; terminal?: boolean; fault?: string; wire?: string };

async function journey(browser: Browser, language: "en" | "de") {
  const s = await session(browser, language), { page, eventually, settle } = s;
  const c = cad(page), n = names[language];
  try {
    await observeArchiveLoads(page);
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts"), async route => {
      const response = await route.fetch(), source = await response.text();
      if (!response.ok() || !source.includes("export async function runShellInput")) throw Error("example input instrumentation missing");
      await route.fulfill({ response, body: source + `
const originalExampleInput = runShellInput;
runShellInput = async function(input) {
  const id = globalThis.__cadExampleRequested;
  const verb = input.requested.commandAddress?.commandId ?? input.requested.action;
  if (id === undefined || verb !== "setActiveExample") return originalExampleInput(input);
  const requested = { ...input.requested, args: { ...input.requested.args, exampleId: id } };
  globalThis.__cadExampleTrace.push({ kind: "submitted", exampleId: id });
  const result = await originalExampleInput({ ...input, requested });
  globalThis.__cadExampleTrace.push({ kind: "settled", exampleId: id, outcome: result.kind });
  return result;
};
` });
    });
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"), async route => {
      const response = await route.fetch(), source = await response.text();
      const marker = "const completion = await awaitOperationSettle(targetSession.instanceId, startedOperation?.operation);";
      if (!response.ok() || !source.includes(marker)) throw Error("example terminal instrumentation missing");
      const observed = `${marker} if ((action.commandAddress?.commandId ?? action.action) === "setActiveExample" && globalThis.__cadExampleTrace) globalThis.__cadExampleTrace.push({ kind: "terminal", started: startedOperation !== undefined, terminal: completion !== null && completion !== undefined, fault: completion?.fault?.fault?.code });`;
      await route.fulfill({ response, body: source.split(marker).join(observed) });
    });
    await page.route(url => decodeURIComponent(url.pathname).endsWith("/🧰️framework/🔨️modules/🧾️app-channel/🎚️interaction-commands/🟦️.ts"), async route => {
      const response = await route.fetch(), source = await response.text();
      if (!response.ok() || !source.includes("export class InteractionCommands")) throw Error("example wire instrumentation missing");
      await route.fulfill({ response, body: source + `
const originalExampleWire = InteractionCommands.prototype.command;
InteractionCommands.prototype.command = function(bytes, viewState, dispatch) {
  if (globalThis.__cadExampleTrace) {
    try {
      const text = JSON.stringify(decodePackValue(bytes));
      if (text.includes("setActiveExample")) globalThis.__cadExampleTrace.push({ kind: "wire", wire: text });
    } catch (error) { globalThis.__cadExampleTrace.push({ kind: "wire-error", error: String(error) }); }
  }
  return originalExampleWire.call(this, bytes, viewState, dispatch);
};
` });
    });
    await boot(s);
    await eventually(async () => { const terminal = (await readArchiveLoads(page)).at(-1)?.terminal; assert.equal(terminal?.state, "ready"); assert.equal(terminal?.completed, terminal?.total); }, 120_000);
    await c.openPanel(panelNames[language].artifact);
    const population = async () => Promise.all(n.windows.map(async name => {
      const world = c.window(name).locator("[data-instances-json]").first();
      const value = await world.getAttribute("data-instances-json", { timeout: 15_000 });
      assert.notEqual(value, null, `${name}: missing world`);
      const ids = (JSON.parse(value!) as { id: string; meshId?: string }[]).filter(row => row.meshId).map(row => row.id).sort();
      assert.equal(new Set(ids).size, ids.length, `${name}: duplicate instance ids`);
      return ids;
    }));
    await s.step("setActiveExample guest command settles and loads each example", async () => {
      const seen = new Map<string, string[][]>();
      const evidence: unknown[] = [];
      for (const id of ["hexagonal-cut-concrete-forest-left", "demo", "", "hexagonal-cut-concrete-forest-left", "demo"]) {
        const beforeLoads = (await readArchiveLoads(page)).length;
        await page.evaluate(id => { const state = window as any; state.__cadExampleTrace = []; state.__cadExampleRequested = id; }, id);
        await c.palette(n.setExample, "editor.setActiveExample");
        await page.locator("[id$=\".setActiveExample.arg.exampleId.input\"]:visible").click({ timeout: 15_000 });
        await page.getByRole("option", { name: n.exampleForest, exact: true }).click();
        await page.locator("[id$=\".setActiveExample-execute\"]:visible").click({ timeout: 15_000 });
        await eventually(async () => {
          const trace = await page.evaluate(() => (window as any).__cadExampleTrace as Trace[]);
          assert.ok(trace.some(row => row.kind === "settled" && row.exampleId === id && row.outcome === "applied"), JSON.stringify(trace));
          assert.ok(trace.some(row => row.kind === "terminal" && row.started && row.terminal && !row.fault), JSON.stringify(trace));
          assert.ok(trace.some(row => row.kind === "wire" && row.wire?.includes("setActiveExample") && row.wire.includes(JSON.stringify(id))), JSON.stringify(trace));
          const loads = await readArchiveLoads(page);
          assert.equal(loads.length, beforeLoads + 1, "each switch must open exactly one archive");
          assert.equal(loads.at(-1)?.terminal?.state, "ready");
          assert.equal(loads.at(-1)?.terminal?.completed, loads.at(-1)?.terminal?.total);
        }, 120_000);
        await c.openPanel(panelNames[language].artifact);
        let current: string[][] = [];
        await eventually(async () => { current = await population(); for (const ids of current) assert.equal(ids.length === 0, id === "", `${id}: wrong world population`); }, 90_000);
        await settle(2000);
        assert.deepEqual(await population(), current, `${id}: instances did not settle`);
        if (seen.has(id)) assert.deepEqual(current, seen.get(id), `${id}: repeated load changed instance identities`);
        else seen.set(id, current);
        assert.equal((await readArchiveLoads(page)).length, beforeLoads + 1, "duplicate archive load after terminal");
        evidence.push({ exampleId: id, counts: current.map(ids => ids.length), ids: current, archiveLoads: 1 });
        await page.evaluate(() => { delete (window as any).__cadExampleRequested; });
      }
      return { switches: evidence };
    });
  } finally { await s.context.close(); }
}

await runJourneys("cad-example-command-probe", journey);
