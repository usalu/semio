/** 🔎️ Read-only CDP witness for packed CAD synthetic archive replay. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFile, stat } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const tag = "[cad-archive-witness]";
const id = "([$_a-zA-Z][$_a-zA-Z0-9]*)";
const sourceCeiling = 24 * 1024 * 1024;

function findOnce(source, pattern, subject) {
  const matches = [...source.matchAll(pattern)];
  assert.equal(matches.length, 1, `Expected one ${subject} point`);
  return matches[0];
}

function point(source, index, kind, condition) {
  const before = source.slice(0, index);
  return {
    kind,
    lineNumber: before.split("\n").length - 1,
    columnNumber: index - before.lastIndexOf("\n") - 1,
    condition,
  };
}

function observe(kind, action) {
  return `(()=>{try{if(String(this.appId).includes("s.cad.cad@1")){${action}}}catch(error){console.debug(${JSON.stringify(tag)},JSON.stringify({kind:"observer-error",at:${JSON.stringify(kind)},message:String(error).slice(0,160)}))}return false})()`;
}

function archiveCondition(kind, archive) {
  return observe(kind, `
    const packet = ${archive};
    const members = packet.members;
    const stamp = performance.timeOrigin + performance.now();
    const kind = ${JSON.stringify(kind)};
    let bytes = 0;
    for (const member of members.slice(0, 32)) bytes += member.envelope_pack.length;
    if (members.length > 32 || bytes > 2097152) {
      console.debug(${JSON.stringify(tag)}, JSON.stringify({kind, stamp, reason:"witness bound", memberCount:members.length}));
    } else {
      const value = input => String(input ?? "").slice(0, 160);
      const ref = entry => [entry.artifact_id, entry.artifact_kind, entry.standard, entry.subset].map(value);
      const header = {kind, stamp, memberCount:members.length, parentPackBytes:packet.parent_pack.length, parentSprBytes:packet.parent_spr.length};
      const rows = members.map(({ordinal, reference, owner, envelope_pack}) => ({
        ordinal, reference:ref(reference), parent:ref(owner.parent), slot:value(owner.slot), child:value(owner.child_id),
        envelopeBytes:envelope_pack.length, envelope:Uint8Array.from(envelope_pack),
      }));
      void Promise.all(rows.map(async ({envelope,...row}) => ({
        ...row, sha256:Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", envelope)), v=>v.toString(16).padStart(2,"0")).join(""),
      }))).then(rows=>console.debug(${JSON.stringify(tag)},JSON.stringify({...header,rows})),()=>console.debug(${JSON.stringify(tag)},JSON.stringify({...header,reason:"digest unavailable"})));
    }
  `);
}

function wireCondition(kind, operation, seq, faultCode, guard = "true") {
  return observe(kind, `
    if (${guard}) console.debug(${JSON.stringify(tag)}, JSON.stringify({
      kind:${JSON.stringify(kind)}, stamp:performance.timeOrigin+performance.now(),
      operation:${operation}, seq:${seq}, code:${faultCode} ?? null,
    }));
  `);
}

export function archiveWitnessPlan(bundle, url) {
  assert.equal(new URL(url, "http://127.0.0.1").pathname, url);
  assert.match(url, /^\/r\/[a-f0-9]{12}\/assets\/[a-zA-Z0-9_-]+\.js$/u);
  const incoming = findOnce(bundle, new RegExp(`async merge\\(${id},${id},${id}\\)\\{(?=const ${id}=${id}\\.merging\\(\\1\\),${id}=await this\\.drive\\("mergeDocumentArchive",)`, "gu"), "archive merge");
  const read = findOnce(bundle, new RegExp(`this\\.cache\\.remember\\(Uint8Array\\.from\\(${id}\\.DocumentArchive\\.archive\\.parent_pack`, "gu"), "archive read");
  const direct = findOnce(bundle, new RegExp(`if\\(${id}\\.kind==="refused"\\)throw new ${id}\\([^;]+\\);(?=if\\(\\1\\.kind==="unanswered"\\)throw new Error)`, "gu"), "archive direct refusal");
  const frame = bundle.slice(Math.max(0, direct.index - 300), direct.index);
  const ledger = findOnce(frame, new RegExp(`const ${id}=${id}\\.seq,${id}=await this\\.ledger\\.send\\(\\2\\.command\\),${id}=${id}\\(\\3,\\1\\),${id}=\\4\\?${id}\\.answer\\(\\1,\\4\\):\\{kind:"unanswered"\\};`, "gu"), "archive reply frame");
  assert.equal(ledger[6], direct[1]);
  const terminal = findOnce(bundle, new RegExp(`const ${id}=${id}\\(${id}\\.outcome\\.fault,${id}\\)\\?\\.code;if\\(typeof \\1=="string"&&${id}\\.includes\\(\\1\\)\\)return\\{code:\\1\\};`, "gu"), "archive acknowledged terminal fault");
  assert.ok(terminal.index < direct.index && direct.index - terminal.index < 700, "Archive relay points do not share the expected driver");
  const body = bundle.slice(Math.max(0, terminal.index - 700), terminal.index);
  const driver = findOnce(body, new RegExp(`async drive\\(${id},${id},${id},${id},${id}\\)\\{`, "gu"), "archive driver");
  const guard = `${driver[1]}==="mergeDocumentArchive"`;
  return {
    url,
    sha256: createHash("sha256").update(bundle).digest("hex"),
    points: [
      point(bundle, incoming.index + incoming[0].length, "merge-input", archiveCondition("merge-input", incoming[1])),
      point(bundle, read.index, "live-archive-read", archiveCondition("live-archive-read", `${read[1]}.DocumentArchive.archive`)),
      point(bundle, direct.index, "direct-refusal", wireCondition("direct-refusal", `${ledger[7]}.operation`, ledger[1], `${terminal[2]}(${direct[1]}.fault,${terminal[4]})?.code`, `${guard}&&${direct[1]}.kind==="refused"&&${ledger[4]}&&"Error" in ${ledger[4]}`)),
      point(bundle, terminal.index, "acknowledged-terminal-fault", wireCondition("acknowledged-terminal-fault", `${driver[2]}.operation`, "null", `${terminal[2]}(${terminal[3]}.outcome.fault,${terminal[4]})?.code`, guard)),
    ],
  };
}

/** 🧷️ Installs non-pausing diagnostic points on a disposable Chrome CDP session before navigation. */
export async function armArchiveWitness(cdp, plan, origin) {
  assert.match(origin, /^http:\/\/127\.0\.0\.1:[1-9][0-9]*$/u);
  await cdp.send("Debugger.enable");
  const ids = [];
  for (const { lineNumber, columnNumber, condition } of plan.points) {
    const { breakpointId } = await cdp.send("Debugger.setBreakpointByUrl", {
      url: `${origin}${plan.url}`, lineNumber, columnNumber, condition,
    });
    ids.push(breakpointId);
  }
  return ids;
}

async function witnessReplay(stage, plan) {
  const { serveStaticSite } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
  const { close, session, shape } = await import("./production/checks-lib.mjs");
  const { server, origin } = await serveStaticSite(stage);
  const evidence = { url: plan.url, sha256: plan.sha256, events: [], nativeErrors: [], phases: [] };
  let test;
  let cdp;
  let phase = "boot";
  let deadline;
  try {
    test = await session(`${origin}/?plugin=cad&role=editor&example=default`);
    const { page, context } = test;
    deadline = setTimeout(() => { void context.close().catch(() => {}); }, 145000);
    page.setDefaultTimeout(9500);
    page.on("console", message => {
      const text = message.text();
      if (text.startsWith(tag + " ") && evidence.events.length < 48) {
        try {
          evidence.events.push({ phase, ...JSON.parse(text.slice(tag.length + 1)) });
        } catch {
          evidence.events.push({ phase, kind: "unparsed-diagnostic-message" });
        }
      }
      if (/original native Pack receiver|plugin\.document-load\.members-differ/u.test(text) && evidence.nativeErrors.length < 16) {
        evidence.nativeErrors.push({ phase, message: text.split("\n")[0].slice(0, 750) });
      }
    });
    cdp = await context.newCDPSession(page);
    const resolved = new Set();
    cdp.on("Debugger.breakpointResolved", ({ breakpointId }) => resolved.add(breakpointId));
    const breakpoints = await armArchiveWitness(cdp, plan, origin);
    const world = page.locator("#cad-play-shape");
    const drawing = page.locator(`${shape}[data-instances-json]`);
    const documents = page.locator('[data-semio-browser-documents]:visible').first();
    const action = (name, parent = documents) => parent.locator(`[data-semio-browser-document-action="${name}"]`);
    const current = documents.locator('[data-semio-browser-document][aria-current="true"]');
    const scene = () => test.snap().then(rows => rows.sort((a, b) => a.id.localeCompare(b.id)));
    const ready = async () => {
      await drawing.waitFor({ timeout: 50000 });
      const state = await test.until(rows => rows.length > 0);
      assert.ok(state, "The synthetic CAD scene did not become ready");
      return scene();
    };
    const list = async () => {
      const toggle = action("list");
      if (await toggle.getAttribute("aria-expanded") !== "true") await toggle.click();
    };
    const navigate = async change => {
      const arrived = page.waitForEvent("framenavigated", { predicate: frame => frame === page.mainFrame(), timeout: 16000 });
      await Promise.all([arrived, change()]);
      return ready();
    };
    const draw = async (before, start, end) => {
      const search = world.locator('[data-slot="window-search-overlay"] button[data-slot="window-pane-chrome-toggle"]');
      if (await search.getAttribute("aria-expanded") !== "true") await search.click();
      const query = world.locator('[data-slot="window-search-body"] [data-slot="search"] input');
      await query.fill("l");
      await query.press("Enter");
      const step = world.locator('[data-slot="window-tool-step-text"]');
      const click = async ([horizontal, vertical]) => {
        const point = await drawing.evaluate((node, at) => {
          const rect = node.getBoundingClientRect();
          const x = Math.round(rect.left + rect.width * at[0]);
          const y = Math.round(rect.top + rect.height * at[1]);
          return node.contains(document.elementFromPoint(x, y)) ? [x, y] : null;
        }, [horizontal, vertical]);
        assert.ok(point, "Synthetic point missed Shape");
        await page.mouse.raw.move(...point);
        await page.mouse.raw.click(...point);
      };
      await step.filter({ hasText: /start point/iu }).waitFor();
      await click(start);
      await step.filter({ hasText: /end point/iu }).waitFor();
      await click(end);
      assert.ok(await test.until(rows => rows.length === before.length + 1), "Synthetic Line did not commit");
      await page.keyboard.press("Escape");
      await documents.and(page.locator('[data-semio-browser-documents="saved"]')).waitFor({ timeout: 17500 });
      return scene();
    };

    await page.goto(test.url, { waitUntil: "domcontentloaded", timeout: 30000 });
    const initial = await ready();
    phase = "first save";
    const saved = await draw(initial, [0.52, 0.65], [0.71, 0.64]);
    await list();
    const documentId = await current.getAttribute("data-semio-browser-document");
    assert.ok(documentId, "No selected synthetic saved document");
    evidence.phases.push({ phase, documentId, objectCount: saved.length });
    phase = "new document";
    const fresh = await navigate(() => action("new").click());
    const previousIds = new Set(initial.map(row => row.id));
    const lineId = saved.find(row => !previousIds.has(row.id))?.id;
    assert.ok(lineId && !fresh.some(row => row.id === lineId));
    phase = "reopen";
    await list();
    await navigate(() => action("open", documents.locator(`[data-semio-browser-document=${JSON.stringify(documentId)}]`)).click());
    assert.deepEqual(await scene(), saved);
    phase = "second save";
    const edited = await draw(saved, [0.52, 0.66], [0.68, 0.73]);
    evidence.phases.push({ phase, documentId, objectCount: edited.length });
    phase = "reload";
    await navigate(() => page.reload({ waitUntil: "domcontentloaded", timeout: 20000 }));
    assert.ok(await test.until(rows => rows.length === edited.length), "The reloaded scene is incomplete");
    assert.deepEqual(await scene(), edited);
    const alert = page.locator("[data-semio-unloaded-documents]:visible");
    await alert.waitFor({ timeout: 8000 }).catch(() => {});
    evidence.phases.push({ phase, objectCount: edited.length, unloaded: await alert.count() });
    evidence.resolvedPoints = breakpoints.filter(id => resolved.has(id)).length;
  } catch (error) {
    evidence.failure = { phase, message: error.message.slice(0, 750) };
    process.exitCode = 1;
  } finally {
    clearTimeout(deadline);
    await cdp?.detach().catch(() => {});
    await test?.close();
    await close();
    server.closeAllConnections();
    await new Promise(done => server.close(done));
    console.log(JSON.stringify(evidence));
  }
}

if (import.meta.url === pathToFileURL(resolve(process.argv[1] ?? "")).href) {
  const [stage, release, asset, mode] = process.argv.slice(2);
  assert.ok(mode === undefined || mode === "--browser", "Only --browser enables the private opt-in capture");
  assert.ok(stage && /^[a-f0-9]{12}$/u.test(release) && /^[a-zA-Z0-9_-]+\.js$/u.test(asset), "Pass the private stage, its exact release ID, and the renderer JS basename");
  const url = `/r/${release}/assets/${asset}`;
  const path = join(stage, url.slice(1));
  assert.ok((await stat(path)).size <= sourceCeiling, "Renderer source exceeds the static witness bound");
  const plan = archiveWitnessPlan(await readFile(path, "utf8"), url);
  for (const row of plan.points) new Function(`return (${row.condition})`);
  if (mode === "--browser") await witnessReplay(stage, plan);
  else console.log(JSON.stringify(plan));
}
