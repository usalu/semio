import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright";

const origin = new URL(process.argv[2] ?? "http://127.0.0.1:6120/");
assert.ok(["localhost", "127.0.0.1", "[::1]"].includes(origin.hostname));
const grid3d = process.env.WFC_PREVIEW_VARIANT === "grid3d";
if (grid3d) origin.searchParams.set("example", "blocks");
const trace = process.env.WFC_BROWSER_RUN ?? "wfc-browser-solve";
assert.match(trace, /^[a-z0-9-]+$/u);
const bootTimeout = Number(process.env.WFC_BROWSER_BOOT_MS ?? 120000);
const thinTrace = process.env.WFC_THIN_TRACE === "1";
assert.ok(Number.isInteger(bootTimeout) && bootTimeout > 0 && bootTimeout <= 240000);
const output = new URL("./🗑️generated/" + trace + "/", import.meta.url);
await mkdir(output, { recursive: true });
const browser = await chromium.launch();
const pages = [
  { locale: "en-US", preview: "Preview", actions: /^Actions/u, solve: "Solve", collapsed: "Finalized · Complete (10/10)" },
  { locale: "de-DE", preview: "Vorschau", actions: /^Aktionen/u, solve: "Lösen", collapsed: "Abgeschlossen · Fertig (10/10)" },
  
];
const attempts = Number(process.env.WFC_TRACE_ATTEMPTS ?? 1);
assert.ok(Number.isInteger(attempts) && attempts >= 1 && attempts <= 4);
let failures = 0;
try {
  for (const [index, { locale, preview, actions, solve, collapsed }] of Array.from({ length: attempts }, () => pages).flat().entries()) {
    const sample = attempts === 1 ? locale : locale + "-" + (index + 1);
    const context = await browser.newContext({ locale, viewport: { width: 1280, height: 720 } });
    await context.addInitScript(() => localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS", "1"));
    const page = await context.newPage();
    await page.route("**/*", async route => {
      if (decodeURI(route.request().url()).includes("/🧵️shard/🟨️shard-worker.js")) {
        const response=await route.fetch(), text=await response.text();
        const first="let result = await actor.api.poll(admitted, msg.commandPage, undefined, msg.budget);";
        const next="result = await actor.api.poll([], undefined, undefined, msg.budget);";
        const effectLog="if(result.effects?.length)console.info(\"WATCH-EFFECTS \"+JSON.stringify({clock:Date.now(),id:requestId,effects:result.effects.map(effect=>({tag:effect.tag,action:effect.val?.params?.action,req:String(effect.val?.req??\"\")}))}));";
        const turnLog = (thinTrace ? 'if((result.status?.tag??result.status)==="idle" || result.commandIngress?.tag==="command-complete")' : "") + 'console.info("WATCH-STATUS " + JSON.stringify({clock:Date.now(),id:requestId,status:result.status?.tag??result.status,nextWake:String(result.nextWake??""),ingress:result.commandIngress?.tag,deferred:result.deferredEvents}));';
        const log='if(result.uiPatches?.length)console.info("WATCH-GUEST "+JSON.stringify({id:requestId,events:admitted.map(e=>e.kind),patches:result.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        if(!text.includes(first)||!text.includes(next))console.error("worker instrumentation did not match");else console.log("worker instrumentation installed");
        const frame="polls.push(await actor.api.poll(batch, undefined, undefined, result.budget));"; const frameAfter='const frameResult=await actor.api.poll(batch, undefined, undefined, result.budget);if(frameResult.uiPatches?.length)console.info("WATCH-FRAME "+JSON.stringify(frameResult.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))));polls.push(frameResult);'; return route.fulfill({response,body:text.replace(first,first+log+effectLog+turnLog).replace(next,next+log+effectLog+turnLog).replace(frame,frameAfter)});
      }      if (decodeURI(route.request().url()).includes("/📬️request-transport/🟦️.ts")) {
        const response=await route.fetch(), text=await response.text();
        const before="if (message.ok) entry.resolve(message.value);";
        const inject='if(message.ok && Array.isArray(message.value?.effects) && message.value.effects.some(effect=>effect.tag==="dispatch-action"))console.info("WATCH-TRANSPORT-EFFECT "+JSON.stringify({clock:Date.now(),id:message.requestId,kind:entry.kind,actions:message.value.effects.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));if(message.ok && Array.isArray(message.value?.uiPatches) && message.value.uiPatches.length)console.info("WATCH-TRANSPORT "+JSON.stringify({id:message.requestId,kind:entry.kind,patches:message.value.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        if(!text.includes(before))console.error("transport instrumentation did not match");else console.log("transport instrumentation installed");
        return route.fulfill({response,body:text.replace(before,inject+before)});
      }      if (decodeURI(route.request().url()).includes("/🧵️turn-dispatch/🟦️.ts")) {
        const response=await route.fetch(), text=await response.text();
        const before="noteCrossingCensusV1(payload.commandPage ?";
        const inject=(thinTrace ? 'if(result.effects.some(effect=>effect.tag==="dispatch-action"))' : "") + 'console.info("WATCH-RAW "+JSON.stringify({clock:Date.now(),events:payload.events.map(e=>e.kind),actions:result.effects.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")})),patches:result.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));';
        const second="for (const turn of settled.turns) noteCrossingCensusV1";
        const secondAfter='for (const turn of settled.turns) {console.info("WATCH-LIFECYCLE "+JSON.stringify({kind,patches:turn.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))}));noteCrossingCensusV1';
        let body=text.replace(before,inject+before);
        body=body.replace(second,secondAfter).replace('}], turn);\n          payload.resolve(settled);','}], turn);}\n          payload.resolve(settled);');
        if(body===text)console.error("dispatch instrumentation did not match");else console.log("dispatch instrumentation installed");
        return route.fulfill({response,body});
      }      if (decodeURI(route.request().url()).includes("/🧺️handle-ui-intake/🟦️.ts")) {
        const response = await route.fetch(), text = await response.text();
        const before = "for (const round of uiPatchAdmissionRoundsV1(surfaceIds))";
        if (!text.includes(before)) console.error("turn instrumentation did not match");
        else console.log("turn instrumentation installed");
        return route.fulfill({response,body:text.replace(before,'console.info("WATCH-TURN "+JSON.stringify(turn.uiPatches.map(p=>({surface:p.surface?.surface,base:String(p.baseRevision),revision:String(p.revision)}))));'+before)});
      }
      if (decodeURI(route.request().url()).includes("/🔗️channel-adapter/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const completion = "for (const subscriber of [...listeners])";
        const reportCompletion = 'console.info("WATCH-COMPLETION " + JSON.stringify({clock:Date.now(),operation:String(published.operation),scope:published.uiScope?.kind,effects:published.requestedEffects.map(effect=>"dispatchAction" in effect ? {dispatchAction:effect.dispatchAction.action,req:String(effect.dispatchAction.req)} : Object.keys(effect)[0])}));';
        const monitorProgress = 'console.info("WATCH-UI-PROGRESS " + JSON.stringify({clock:Date.now(),scope:progress.uiScope?.kind}));';
        const progressBlock = "requireChannel(instanceId).onOperationProgress((progress) => {\n";
        if (!text.includes(completion) || !text.includes(progressBlock)) throw new Error("channel instrumentation did not match");
        return route.fulfill({ response, body: text.replace(completion, reportCompletion + completion).replace(progressBlock, progressBlock + monitorProgress) });
      }
      if (decodeURI(route.request().url()).includes("/🧩️module-loader/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const needle = "if (events.length === 0) return {};";
        const record = 'console.info("WATCH-REFRESH " + JSON.stringify({clock:Date.now(),instanceId,surfaces:events.map(event=>event.payload.surface?.surface??null)}));';
        if (!text.includes(needle)) throw new Error("refresh instrumentation did not match");
        const settle = 'needsDrain = wireTurnStatusTag(settled.status) === "more-work";';
        const report = 'console.info("WATCH-REFRESH-RETURN " + JSON.stringify({clock:Date.now(),instanceId,status:wireTurnStatusTag(settled.status),stop,owed,pending:pending.size,actions:settled.effects.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        if (!text.includes(settle)) throw new Error("refresh handoff instrumentation did not match");
        return route.fulfill({ response, body: text.replace(needle, record + needle).replace(settle, settle + report) });
      }
      if (decodeURI(route.request().url()).includes("/🚚️handle-turn-drive/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const needle = 'if (outcome.stopped === "idle" && outcome.nextWake !== null && live())';
        const record = 'console.info("WATCH-DRAIN " + JSON.stringify({clock:Date.now(),instanceId,polls:outcome.polls,stopped:outcome.stopped,nextWake:String(outcome.nextWake??"")}));';
        if (!text.includes(needle)) throw new Error("drain instrumentation did not match");
        const parked = "pendingCompletionEffects.set(instanceId, leftover);";
        const parkedLog = 'const actions=leftover.filter(effect=>effect.tag==="dispatch-action");if(actions.length)console.info("WATCH-PARKED " + JSON.stringify({clock:Date.now(),instanceId,actions:actions.map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        if (!text.includes(parked)) throw new Error("parked effect instrumentation did not match");
                const declare = "const pending = frames.some";
        const declareMark = 'if(leftover.some(effect=>effect.tag==="dispatch-action"))console.info("WATCH-JOB-LEFTOVER "+JSON.stringify({clock:Date.now(),instanceId,actions:leftover.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        const routed = 'const routeHostEffects = (instanceId, effects, port, route = "other") => effects.filter((effect) => {';
        const routedMark = 'if(effect.tag==="dispatch-action")console.info("WATCH-ROUTE-EFFECT "+JSON.stringify({clock:Date.now(),instanceId,route,action:effect.val?.params?.action,req:String(effect.val?.req??"")}));';
        if (!text.includes(routed)) throw new Error("host effect route instrumentation did not match");
        const queued = "const promoted = promoteShellSendMessages(instanceId, leftover, outFrames);";
        const queuedMark = 'if(leftover.some(effect=>effect.tag==="dispatch-action"))console.info("WATCH-COMMAND-LEFTOVER "+JSON.stringify({clock:Date.now(),instanceId,command:inspected.actionId,operation:inspected.operation,actions:leftover.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        const partition = "const requestedEffects = unsolicited.map(wireEffectToFriendly).filter((effect) => effect !== null);";
        const markPartition = 'if(unsolicited.some(effect=>effect.tag==="dispatch-action"))console.info("WATCH-UNSOLICITED "+JSON.stringify({clock:Date.now(),instanceId,operation:inspected.operation,actions:unsolicited.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        if ((!text.includes(queued) && !text.includes(partition)) || !text.includes(declare)) throw new Error("job and command effect instrumentation did not match");
        return route.fulfill({ response, body: text.replace(needle, record + needle).replace(parked, parked + parkedLog).replace(declare, declareMark + declare).replace(queued, queuedMark + queued).replace(partition, partition + markPartition).replace(routed, routed + routedMark) });
      }
      if (decodeURI(route.request().url()).includes("/🔁️turn-settle/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const needle = "effects: consumeTypedOperationEffects(results.flatMap";
        const mark = 'const actions=results.flatMap(result=>result.effects).filter(effect=>effect.tag==="dispatch-action");if(actions.length)console.info("WATCH-SETTLE-EFFECT "+JSON.stringify({clock:Date.now(),call:call?.label,actions:actions.map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        if (!text.includes(needle)) throw new Error("settled effect instrumentation did not match");
        return route.fulfill({ response, body: text.replace(/return \{\s*uiPatches: results\.flatMap(?=[\s\S]{0,180}effects: consumeTypedOperationEffects)/u, source => mark + source) });
      }
      if (decodeURI(route.request().url()).includes("/🔁️dispatch-media-and-extension-effects/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const needle = "const { action: dispatchActionId, args: dispatchArgs, delayMs } = effect.dispatchAction;";
        const mark = 'console.info("WATCH-SHELL-EFFECT "+JSON.stringify({clock:Date.now(),action:dispatchActionId,req:String(effect.dispatchAction.req),current:isCurrentEffectOwner(effectOwner),inputSeq:effectOwner.inputSeq}));';
        const activate = "if (!current()) return;";
        const markActivate = 'console.info("WATCH-SCHEDULED-EFFECT "+JSON.stringify({clock:Date.now(),action,current:current()}));';
        if (!text.includes(needle) || !text.includes(activate)) throw new Error("shell effect instrumentation did not match");
        return route.fulfill({ response, body: text.replace(needle, needle + mark).replace(activate, markActivate + activate) });
      }
      if (decodeURI(route.request().url()).includes("/📥️invocation-frames/🟦️.ts")) {
        const response = await route.fetch();
        const text = await response.text();
        const read = "const leftover = pendingTurnEffects.get(instanceId) ?? [];";
        const mark = 'if(leftover.some(effect=>effect.tag==="dispatch-action"))console.info("WATCH-INVOCATION-LEFTOVER "+JSON.stringify({clock:Date.now(),instanceId,command:actionId,actions:leftover.filter(effect=>effect.tag==="dispatch-action").map(effect=>({action:effect.val?.params?.action,req:String(effect.val?.req??"")}))}));';
        if (!text.includes(read)) throw new Error("invocation effect instrumentation did not match");
        return route.fulfill({ response, body: text.replace(read, read + mark) });
      }
      if (!decodeURI(route.request().url()).includes("/🧵️retained/🖼️surface/")) return route.continue();
      const response = await route.fetch(), text = await response.text();
      const before = 'if (this.#closing || this.#patch || base !== source.view.revision || next <= base)';
      const after = 'console.info("WATCH-BEGIN "+JSON.stringify({identity:this.identity,closing:this.#closing,patch:!!this.#patch,base,current:source.view.revision,next}));if (this.#closing || this.#patch || base !== source.view.revision || next <= base)';
      if (!text.includes(before)) { console.error("surface instrumentation did not match"); return route.fulfill({response}); }
      console.log("surface instrumentation installed");
      return route.fulfill({response,body:text.replace(before,after)});
    });
    const errors = [];
    const messages = [];
    const resources = [];
    const streamFrames = [];
    page.on("framenavigated", frame => { if (frame === page.mainFrame()) messages.push(["navigation", JSON.stringify({ clock: Date.now(), url: frame.url() })]); });
    page.on("pageerror", error => errors.push(error.message));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
      if (messages.length < 10000 && /WATCH-|reactor more-work|surface-reconcile|toolRunStart/u.test(message.text())) messages.push([message.type(), message.text().slice(0, 10000)]);
    });
    page.on("response", response => {
      if (decodeURI(response.url()).includes("🔌️plugin-modules/") || response.status() >= 400) {
        resources.push({ url: response.url(), status: response.status() });
      }
    });
    page.on("requestfailed", request => errors.push(request.url() + " " + request.failure()?.errorText));
    page.on("worker", worker => messages.push(["worker", worker.url()]));
    page.on("websocket", socket => {
      if (new URL(socket.url()).pathname !== "/semio-stream-mux") return;
      socket.on("framereceived", ({ payload }) => {
        if (streamFrames.length < 20) streamFrames.push(String(payload));
      });
      socket.on("socketerror", error => errors.push(String(error)));
    });
    try {
      await page.goto(origin.href, { waitUntil: "domcontentloaded", timeout: 90000 });
      const panel = page.getByRole("tabpanel", { name: preview, exact: true }).filter({ visible: true }).first();
      const introduction = page.locator('[id="ui.introduction.skip"]').filter({ visible: true });
      await panel.or(introduction).first().waitFor({ state: "visible", timeout: bootTimeout });
      if (await introduction.isVisible()) await introduction.click();
      const source = grid3d ? page.getByRole("tabpanel", { name: locale === "de-DE" ? "Raster" : "Grid", exact: true }).filter({ visible: true }).first() : panel;
      await source.getByRole("button", { name: actions }).first().click({ timeout: 15000 });
      await source.getByRole("button", { name: solve, exact: true }).first().click({ timeout: 15000 });
      const tab = page.locator('[data-tab-id="framework.panel.toolRun"]').filter({ visible: true }).first();
      await tab.waitFor({ timeout: 15000 });
      if (await tab.getAttribute("data-active") !== "true") await tab.click({ timeout: 15000 });
      const world = panel.locator(".semio-world-3d-host");
      const solved = world.filter({ visible: true }).and(page.locator('[data-status-json*=' + JSON.stringify(grid3d ? '"state":"solved"' : "Solved 3 of 3 slots.") + ']'));
      const observe = async mark => messages.push(["probe", JSON.stringify({
        mark, clock: Date.now(),
        terminal: await page.locator('[data-ui-node-key^="framework.toolRun."][data-ui-node-key$=".status"]').allTextContents(),
        world: await world.getAttribute("data-status-json").catch(() => null),
        instances: JSON.parse(await world.getAttribute("data-instances-json").catch(() => null) ?? "[]").length,
      })]);
      await page.getByText(collapsed, { exact: true }).filter({ visible: true }).first().waitFor({ timeout: 90000 });
      await observe("terminal");
      try {
        await solved.waitFor({ timeout: 15000 });
        await observe("solved unaided");
      } catch (error) {
        await observe("stale before input");
        await page.keyboard.press("Escape");
        await solved.waitFor({ timeout: 4000 }).catch(() => {});
        await observe("after Escape");
        if (!(await solved.isVisible())) {
          await page.locator('[id="os.task-manager"]').filter({ visible: true }).first().click({ timeout: 5000 });
          await solved.waitFor({ timeout: 6000 }).catch(() => {});
          await observe("after Tasks");
        }
        throw error;
      }
      assert.ok(resources.some(response => response.status === 200 && decodeURI(response.url).includes("🀄️wfc/") && /[.]wasm(?:[?]|$)/u.test(response.url)), "the browser loaded WFC WebAssembly");
      console.log(locale + " WFC 3D solve reached " + collapsed);
    } catch (error) {
      failures++;
      console.error(locale, String(error));
    } finally {
      const text = await page.locator("body").innerText({ timeout: 3000 }).catch(() => "");
      await writeFile(new URL(sample + ".json", output), JSON.stringify({ text, errors, messages, resources, streamFrames }, null, 2));
      await page.screenshot({ path: fileURLToPath(new URL(sample + ".png", output)), timeout: 8000 }).catch(() => {});
      await context.close();
    }
    if (failures > 0) break;
  }
} finally {
  await browser.close();
}
process.exitCode = failures > 0 ? 1 : 0;
