import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";
import { APPS } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/apps.mjs";
import { Ctx } from "../../../🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3/lib.mjs";

const [action, url = APPS["2d"].url, trace] = process.argv.slice(2);
assert.ok(["bar", "region", "region-default", "region-too-fine"].includes(action));
const app = { ...APPS["2d"], url };
const output = fileURLToPath(new URL(`./🗑️generated/fem-2d-authoring-exact-${action}-${new URL(url).port}`, import.meta.url));
const browser = await chromium.launch();
const ctx = new Ctx(app, browser, { out: output, shots: output });
try {
  await ctx.init();
  if (trace === "trace" || trace === "skip") {
    await ctx.page.route("**/*", async route => {
      const url = decodeURIComponent(route.request().url());
      if (url.includes("host-effects/📡️operation-subscriptions/🟦️.ts")) {
        const response = await route.fetch();
        const source = await response.text();
        assert.ok(source.includes("settleOperation(completion);"));
        const observed = source.replace("settleOperation(completion);", "console.log('[FEM COMPLETION]', JSON.stringify(completion, (_, value) => typeof value === 'bigint' ? value.toString() : value)); settleOperation(completion);");
        return route.fulfill({ response, body: observed });
      }
      if (url.includes("ShellHost/🔁️contributions-refresh/🟦️.ts")) {
        const response = await route.fetch();
        let source = await response.text();
        const start = "const generation = ++refreshGenerationRef.current;";
        const guard = "if (generation !== refreshGenerationRef.current && !(replaceBodies && generation === replaceBodiesGenerationRef.current)) return;";
        assert.ok(source.includes(start) && source.includes(guard));
        source = source.replace(start, `${start} console.log('[FEM REFRESH START]', JSON.stringify({generation,scope:scopeArg.kind,replaceBodies}));`);
        source = source.replaceAll(guard, `console.log('[FEM REFRESH GUARD]', JSON.stringify({generation,current:refreshGenerationRef.current,scope:scopeArg.kind,replaceBodies})); ${guard}`);
        if (trace === "skip") source = source.replace("if (sectionRequest) {", "if (sectionRequest && !window.__femSkipSections) {");
        return route.fulfill({ response, body: source });
      }
      if (!url.includes("command-bar/🔸️command/")) return route.continue();
      const response = await route.fetch();
      const source = await response.text();
      const needle = "void onActionStable({ controllerId: target.app.controllerId, action: commandId, commandAddress: address, args: args ?? {} });";
      assert.ok(source.includes(needle));
      const observed = source.replace(needle, "void onActionStable({ controllerId: target.app.controllerId, action: commandId, commandAddress: address, args: args ?? {} }).then(outcome => console.log('[FEM OUTCOME]', JSON.stringify(outcome)), error => console.log('[FEM OUTCOME ERROR]', String(error)));");
      await route.fulfill({ response, body: observed });
    });
    const cdp = await ctx.context.newCDPSession(ctx.page);
    const pending = [];
    await cdp.send("Debugger.enable");
    cdp.on("Debugger.scriptParsed", event => {
      if (!event.url.includes("command")) return;
      pending.push((async () => {
        const { scriptSource } = await cdp.send("Debugger.getScriptSource", { scriptId: event.scriptId });
        if (!scriptSource.includes("resolveSyncTargetSession()") || !scriptSource.includes("commandOwnerPluginId(address.owner)")) return;
        console.log(JSON.stringify({ traceScript: event.url }));
        const lines = scriptSource.split("\n");
        const points = [
          ["if (session === null || session === void 0 || target === null)", "console.log('[FEM TRACE] target',JSON.stringify({commandId,session:!!session,target:target&&{pluginId:target.pluginId,instanceId:target.instanceId,role:target.app?.role}})),false"],
          ["const ownerPluginId = commandOwnerPluginId(address.owner)", "console.log('[FEM TRACE] address',JSON.stringify({commandId,address,targetPlugin:target.pluginId,plugins:loadedPlugins.map(x=>x.handle.pluginId)})),false"],
          ["if (commandRoutesThroughInputFunnelV1(commandId,", "console.log('[FEM TRACE] kind',JSON.stringify({commandId,definition:resolvedCommands.find(x=>commandAddressKey(x.address)===commandAddressKey(address))?.definition})),false"],
          ["void onActionStable({ controllerId: target.app.controllerId", "console.log('[FEM TRACE] funnel',JSON.stringify({commandId,controllerId:target.app.controllerId,address,args})),false"],
          ["const commandOrigin = captureDialogOrigin(session)", "console.log('[FEM TRACE] dispatch',JSON.stringify({commandId,address,args})),false"],
          ["if (!isCurrentDialogOrigin(commandOrigin))", "console.log('[FEM TRACE] origin',JSON.stringify({commandId,current:isCurrentDialogOrigin(commandOrigin)})),false"],
          ["if (directBrowserActor !== null)", "console.log('[FEM TRACE] actor',JSON.stringify({commandId,actor:directBrowserActor!==null})),false"],
          ["if (!isCurrentEffectOwner(commandOwner))", "console.log('[FEM TRACE] owner',JSON.stringify({commandId,current:isCurrentEffectOwner(commandOwner)})),false"],
        ];
        for (const [needle, condition] of points) {
          const lineNumber = lines.findIndex(line => line.includes(needle));
          if (lineNumber < 0) { console.log(JSON.stringify({ traceMissing: needle })); continue; }
          const result = await cdp.send("Debugger.setBreakpoint", { location: { scriptId: event.scriptId, lineNumber }, condition: `typeof commandId !== 'undefined' && commandId === 'addRegion' && (${condition})` });
          console.log(JSON.stringify({ traceBreakpoint: needle, location: result.actualLocation }));
        }
        for (const [needle, condition, occurrence] of [
          ["if (!isCurrentEffectOwner(commandOwner)) return;", "console.log('[FEM TRACE] response-owner',isCurrentEffectOwner(commandOwner)),false", 1],
          ["applyHistoryPatch(response.historyPatch)", "console.log('[FEM TRACE] response',JSON.stringify({history:!!response.historyPatch,output:response.output,scope:response.uiScope})),false", 0],
          ["if (isViewerReadOnlyFault(error))", "console.log('[FEM TRACE] rejection',JSON.stringify({error:String(error),fault:error.fault})),false", 0],
        ]) {
          const positions = lines.flatMap((line, index) => line.includes(needle) ? [index] : []);
          if (positions[occurrence] === undefined) continue;
          const result = await cdp.send("Debugger.setBreakpoint", { location: { scriptId: event.scriptId, lineNumber: positions[occurrence] }, condition });
          console.log(JSON.stringify({ traceBreakpoint: needle, location: result.actualLocation }));
        }
      })().catch(error => console.log(JSON.stringify({ traceError: String(error) }))));
    });
    ctx.page.on("console", message => { if (/\[FEM (TRACE|OUTCOME|COMPLETION|REFRESH)/.test(message.text())) console.log(message.text()); });
    ctx.page.on("pageerror", error => console.log("[FEM PAGE ERROR] " + (error.stack ?? String(error))));
    ctx.tracePending = pending;
  }
  await ctx.boot(180000);
  if (ctx.tracePending) await Promise.allSettled(ctx.tracePending);
  await ctx.page.evaluate(() => {
    window.seedClicks = [];
    document.addEventListener("click", event => {
      const target = event.target.closest("button");
      if (target?.id.includes("execute")) window.seedClicks.push(target.id);
    }, true);
  });
  if (trace === "skip") await ctx.page.evaluate(() => document.addEventListener("click", event => { if (event.target.closest("button")?.id.includes("addRegion-execute")) window.__femSkipSections = true; }, true));
  const isBar = action === "bar";
  const tooFine = action === "region-too-fine";
  const group = isBar ? "Elements" : "Regions";
  const originalCount = await ctx.groupCount(group);
  const previous = await ctx.entityIds(group);
  const args = isBar
    ? { start: "n1", end: "n2", materialId: "steel", sectionId: await ctx.refId("Sections") }
    : { x: 20, y: 20, width: 4, height: 4, materialId: "steel", thickness: 0.2, ...(action === "region" ? { meshSize: 1.5 } : tooFine ? { meshSize: 1 } : {}) };
  assert.ok(originalCount > 0 && (!isBar || args.sectionId));
  if (tooFine) {
    const notice = ctx.page.locator('[data-notice-code="fem2d.region.mesh-size-capacity"]');
    await ctx.runAction("addRegion", args);
    const alert = await notice.textContent({ timeout: 30000 });
    assert.match(alert, /mesh size of 1 is too fine for this region/i);
    assert.deepEqual(await ctx.entityIds(group), previous);
    assert.equal(await ctx.groupCount(group), originalCount);
    console.log(JSON.stringify({ action, before: originalCount, after: await ctx.groupCount(group), alert }));
  } else {
    const added = await ctx.runAction(isBar ? "addBar" : "addRegion", args, {
      verify: { pre: async () => originalCount, post: async count => (await ctx.groupCount(group)) === count + 1 },
      timeout: trace === "skip" || trace === "long" ? 180000 : 35000,
    });
    const after = await ctx.groupCount(group);
    console.log(JSON.stringify({ action, args, before: originalCount, after, clicks: await ctx.page.evaluate(() => window.seedClicks), result: added.observed, consoleReport: ctx.consoleSince(0), ...(trace === "trace" ? { regionNodes: await ctx.page.evaluate(() => [...document.querySelectorAll('[role="tree"] button,[role="tree"] [role="button"]')].filter(e => /Regions \(\d+\)/.test(e.textContent)).map(e => ({ id: e.id, text: e.textContent.trim(), visible: e.getClientRects().length > 0 }))), logs: ctx.logs } : {}) }));
    assert.ok(added.pass, added.observed);
    assert.equal(after, originalCount + 1);
    if (!isBar) {
      await ctx.panel("Artifact", true);
      await ctx.expandGroup(group);
      const selected = await ctx.selectRow(/· Region ·/iu);
      if (!selected.ok) console.log((await ctx.aria()).split("\n").filter(line => /region|points/i.test(line)).join("\n"));
      assert.ok(selected.ok, selected.why);
      const newRegion = (await ctx.selection()).id;
      assert.ok(newRegion && newRegion !== "r1" && !previous.includes(newRegion), "new region has its own ID");
      const field = await ctx.field("Mesh Size", ["region.mesh-size"]);
      assert.ok(field, "new region reports its mesh size");
      const meshSize = Number(await ctx.readField(field));
      assert.ok(args.meshSize === undefined ? meshSize >= 1.4 && meshSize < 1.5 : meshSize === args.meshSize, `mesh size ${meshSize}`);
      console.log(JSON.stringify({ newRegion, meshSize }));
    }
  }
  assert.equal(ctx.consoleSince(0).fatal, 0, "no fatal browser errors");
} finally {
  await browser.close();
}
