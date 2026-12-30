import type { Browser } from "playwright";
import { join } from "node:path";
import { python } from "./command-python.ts";
import { fixtures, rawStorage, reload, reveal, runSteps, session, storedSizes, uiControl, verdicts } from "./journey-kit.ts";

if (!process.env.PDF_JOURNEY_OUT) throw new Error("Set PDF_JOURNEY_OUT for this optional gate");
const folder = join(fixtures, "portable-font");
const seed = join(process.cwd(), "🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🖥️share-tech-mono/💻️ShareTechMono-Regular.ttf");
const run = (...args: string[]) => {
  const result = Bun.spawnSync([...python, join(import.meta.dir, "portable-font-oracle.py"), ...args], { stdout: "pipe", stderr: "pipe" });
  return { ok: result.exitCode === 0, output: (result.exitCode === 0 ? result.stdout.toString() : result.stderr.toString()).trim().slice(-2000) };
};
const sum = (rows: Record<string, number>) => Object.values(rows).reduce((a,b) => a+b, 0);

async function gate(browser: Browser) {
  const pane = await session(browser, "en-US", "portable-font", undefined, { officialProof: true });
  const result: Record<string, unknown> = {};
  let pass = false;
  try {
    const built = run("fixture", folder, seed);
    if (!built.ok) throw new Error("font fixture failed: " + built.output);
    const fixture = await Bun.file(join(folder, "fixture.json")).json() as { quick: number[]; fontBytes: number; fontSha256: string };
    result.fixture = fixture;
    const opened = await pane.open(join(folder, "source.pdf"));
    if (!opened.notice.startsWith("shell.documentTransfer.file-opened|")) throw new Error(opened.notice);
    await pane.page.waitForTimeout(3000);
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await pane.page.waitForTimeout(3000);
    const before = await storedSizes(pane.page);
    const marker = await pane.page.locator(".semio-canvas-2d-host canvas").first().evaluate(node => {
      const canvas = node as HTMLCanvasElement, rect = canvas.getBoundingClientRect();
      const { data } = canvas.getContext("2d")!.getImageData(0,0,canvas.width,canvas.height);
      let left = Infinity, top = Infinity, right = -1;
      for (let y=0;y<canvas.height;y++) for (let x=0;x<canvas.width;x++) {
        const at=(y*canvas.width+x)*4;
        if (data[at]!>240 && data[at+1]!<20 && data[at+2]!<20) { left=Math.min(left,x); top=Math.min(top,y); right=Math.max(right,x+1); }
      }
      if (!Number.isFinite(left) || right<=left) throw new Error("red page marker is absent");
      const factor=rect.width/canvas.width;
      return { x:rect.left+left*factor, y:rect.top+top*factor, zoom:(right-left)*factor/80 };
    });
    const q=fixture.quick;
    await pane.page.mouse.click(marker.x+((q[0]!+q[2]!)/2-40)*marker.zoom, marker.y+((q[1]!+q[3]!)/2-40)*marker.zoom);
    await pane.page.waitForTimeout(2000);
    await pane.showTab("pdf.object");
    if (!await reveal(pane.page,"pdf.object",'[data-ui-node-key="pdf-object-font-file"], [id$="/pdf-object-font-file"]')) throw new Error("font file control absent");
    const started = Date.now();
    const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser",{timeout:30000}),uiControl(pane.page,"pdf-object-font-file").then(control=>control.click())]);
    await chooser.setFiles(join(folder,"large-font.ttf"));
    let stable = 0, prior = -1, latest = before;
    for (const deadline=Date.now()+180000;Date.now()<deadline && stable<3;) {
      await pane.page.waitForTimeout(1000);
      latest=await storedSizes(pane.page);
      const size=sum(latest);
      stable = size > sum(before) && size===prior ? stable+1 : 0;
      prior=size;
    }
    result.archive = { before:sum(before), after:sum(latest), delta:sum(latest)-sum(before), largeDelta:sum(latest)-sum(before)>262144, stableSamples:stable, waitMs:Date.now()-started, limitation:"Aggregate store sizes do not prove document-archive identity." };
    if (stable<3) throw new Error("font edit did not reach changed stable browser storage");
    const sourceBytes = Buffer.from(await Bun.file(join(folder,"large-font.ttf")).arrayBuffer());
    const storage = await rawStorage(pane.page);
    const sourceBase64 = Buffer.from(sourceBytes.toString("base64"));
    const matches = Object.entries(storage).filter(([key, value]) => {
      if (!key.startsWith("semio.backbone/documents/") || !key.includes("\0")) return false;
      const bytes = Buffer.from(value,"base64");
      return bytes.indexOf(sourceBytes) >= 0 || bytes.indexOf(sourceBase64) >= 0;
    });
    result.sourceCustody = matches.length ? { state:"literal-present-in-document-row", rows:matches.length, limitation:"Effective folder mirror and owner have not been independently proven." } : { state:"opaque", limitation:"Full uploaded font bytes were not identified in accessible document-row values." };
    await pane.shot("portable-font-before-reload");
    const first = await pane.save("portable-font-before-reload.pdf",240000);
    const checkedBefore = run("check",first.path,folder);
    result.before = checkedBefore;
    if (!checkedBefore.ok) throw new Error("pre-reload readers: "+checkedBefore.output);
    const reloading=Date.now();
    await reload(pane.page);
    result.reloadMs=Date.now()-reloading;
    result.notices=(await pane.notices()).slice(-8);
    await pane.shot("portable-font-after-reload");
    const second=await pane.save("portable-font-after-reload.pdf",240000);
    const checkedAfter=run("check",second.path,folder);
    result.after=checkedAfter;
    result.faults=pane.faults.slice(0,12);
    if (!checkedAfter.ok) throw new Error("post-reload readers: "+checkedAfter.output);
    if (pane.faults.length) throw new Error("browser reported a fault");
    pass=true;
  } catch (error) {
    result.error=String(error).slice(0,1000);
    result.faults=pane.faults.slice(0,12);
  } finally {
    verdicts.push({step:"portable large font survives archive reload and both PDF readers",pass,evidence:result});
    await pane.context.close();
  }
}

await runSteps(["portable-font"],{"portable-font":gate});
