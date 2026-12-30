import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { readSitePromotionCandidateV1, SITE_MANIFEST } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { contentHostsDe, contentHostsEn } from "../../../../../../../../🧰️framework/🔨️modules/🖱️ui/🌐️i18n/🧩️content-hosts/🟦️.ts";
import fixture from "../../../../../../../../🏢️semio-tech/🎡️play/🧪️tests/🎭️acceptance/🧫️fixtures/🌊️flow/🔣️.json" with { type: "json" };
import empty from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/🫥️empty-hint/🗣️labels/🔣️.json" with { type: "json" };
import operators from "../../../../../../../../✏️s/🔌️plugins/🌊️flow/🧩️extensions/🔤️primitive/🌐️translations/🔣️.json" with { type: "json" };
import { serveFlowSiteV1 } from "./serve.ts";

export function pinchFramesV1(rect: {x:number;y:number;width:number;height:number}) {
  if (rect.width < 120 || rect.height < 120) throw new Error("Canvas too small for pinch");
  const x = rect.x + rect.width / 2, y = rect.y + rect.height / 2;
  const pair = (radius:number) => [{x:x-radius,y,id:1},{x:x+radius,y,id:2}];
  return [{type:"touchStart" as const,touchPoints:pair(25)},{type:"touchMove" as const,touchPoints:pair(55)},{type:"touchEnd" as const,touchPoints:[]}];
}

if (import.meta.main) {
  const [candidate, digest] = process.argv.slice(2);
  if (!candidate || !/^[0-9a-f]{64}$/.test(digest ?? "")) throw new Error("Usage: touch-candidate.ts <candidate> <accepted-receipt-sha256>");
  const checked = await readSitePromotionCandidateV1(candidate, digest!);
  if (!checked.release) throw new Error("Versioned candidate required");
  const [{ chromium }, { expect }] = await Promise.all([import("playwright"), import("@playwright/test")]);
  const server = await serveFlowSiteV1(candidate, 0, new Map(checked.files.map(f => [f.path, f.sha256])));
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    browser = await chromium.launch({ channel: "chrome", args: ["--enable-unsafe-webgpu", "--enable-gpu", ...(process.platform === "darwin" ? ["--use-angle=metal"] : [])] });
    for (const language of ["en", "de"] as const) {
      const context = await browser.newContext({locale: language === "en" ? "en-US" : "de-DE", viewport:{width:390,height:844}, isMobile:true, hasTouch:true});
      const page = await context.newPage(), errors:string[] = [];
      page.on("pageerror", e => errors.push(e.message));
      page.on("console", m => { if(m.type() === "error") errors.push(m.text()); });
      page.on("response", r => {if(r.url().startsWith(server.origin.href+"r/"+checked.release+"/") && r.status() >= 400) errors.push(String(r.status())+" "+r.url())});
      try {
        await page.goto(server.origin.href, {waitUntil:"domcontentloaded",timeout:90000});
        const graph = page.locator(`[data-surface-id="${fixture.surface}"][data-host-snapshot-json]`);
        await expect(graph).toBeVisible({timeout:90000});
        const before = JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!).widgets.map((w:{id:string})=>w.id);
        await graph.getByRole("button",{name:empty.search[language],exact:true}).tap();
        await graph.getByRole("textbox").fill(fixture.firstVisit.operator);
        await graph.getByRole("option").filter({has:page.getByText(fixture.firstVisit.operator,{exact:true})}).first().tap();
        await expect.poll(async()=>JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!).widgets.filter((w:{id:string})=>!before.includes(w.id)).length,{timeout:30000}).toBe(1);
        const id = JSON.parse((await graph.getAttribute("data-host-snapshot-json"))!).widgets.find((w:{id:string})=>!before.includes(w.id)).id;
        const node = graph.locator(`[data-graph-outline-node="${id}"] > button`).first();
        await node.tap();
        await expect(graph).toHaveAttribute("data-diagram-focused-node", id);
        const canvas = graph.locator("canvas").filter({visible:true}).first();
        const rect = await canvas.boundingBox(); if(!rect) throw new Error("Graph canvas unavailable");
        const zoom = () => graph.evaluate(host=>{const c=[...host.querySelectorAll("canvas")].find(e=>"dagLayoutProbe" in e) as (HTMLCanvasElement & {dagLayoutProbe:{frame:string}})|undefined;return c ? JSON.parse(c.dagLayoutProbe.frame).camera.zoom as number : 0});
        const beforeZoom = await zoom(), cdp = await context.newCDPSession(page);
        for (let attempt = 0; attempt < 4; attempt++) {
          const previous = await zoom();
          if (attempt > 0 && previous >= 1.6) break;
          for (const frame of pinchFramesV1(rect)) await cdp.send("Input.dispatchTouchEvent", frame);
          await expect.poll(zoom, { timeout: 10000 }).toBeGreaterThan(previous);
        }
        await node.tap();
        const channel = operators[fixture.firstVisit.operator].channels[fixture.firstVisit.input][language];
        const text = (language === "en" ? contentHostsEn : contentHostsDe).nodeGraph.editInput.label.normal.replace("{{name}}", channel);
        const editor = graph.getByRole("button",{name:new RegExp("^"+text.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"(: .*)?$")}).first();
        await expect(editor).toBeVisible({timeout:10000});
        await editor.tap();
        const control = graph.getByRole("textbox", { name: text }).or(graph.getByRole("spinbutton", { name: text }));
        await control.fill(String(fixture.firstVisit.value));
        await graph.getByRole("form", { name: text, exact: true }).locator("button[type=submit]").tap();
        await expect(node).toContainText(String(fixture.firstVisit.value));
        if(errors.length) throw new Error(errors.join("\n"));
        console.log(JSON.stringify({language,release:checked.release,receiptSha256:digest,beforeZoom,afterZoom:await zoom(),result:"passed",limitations:"CDP synthetic touch, not physical-device proof"}));
      } finally { await context.close(); }
    }
    const now = createHash("sha256").update(await readFile(join(resolve(candidate),SITE_MANIFEST))).digest("hex");
    if(now !== digest) throw new Error("Candidate receipt changed");
  } finally {
    try { await browser?.close(); } finally { await server.close(); }
  }
}
