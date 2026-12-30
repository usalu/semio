import type { Browser } from "playwright";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fixtures, root, runSteps, session, uiControl, verdicts } from "./journey-kit.ts";
import { build, folder, oracle } from "./wave3-fixtures.ts";

/** 🖼️ How large a photograph goes in: JPEG and PNG of rising sizes, one per fresh document, until one is refused. Per size: taken or not, time, notices, the saved file holds the picture unchanged, and the editor still takes input.
 * Usage: `PDF_PANE_URL=<address> PDF_JOURNEY_OUT=<name> repo <this file> [jpeg png]` from the repo root.
 * @see ./wave3-fixtures.ts */
const SIZES = [100_000, 300_000, 600_000, 1_000_000, 2_000_000, 4_000_000, 7_000_000];
await build();
const sharp = createRequire(join(root, "package.json"))("sharp") as typeof import("sharp");
const sizes = join(fixtures, "photo-sizes");

/** 🎲️ A picture of random grey-free noise whose encoded file is close to `bytes`: the edge follows from the bytes a noise pixel costs in that format. */
async function picture(format: "jpeg" | "png", bytes: number) {
  const path = join(sizes, `${bytes}.${format === "jpeg" ? "jpg" : "png"}`);
  if (await Bun.file(path).exists()) return path;
  const edge = Math.round(Math.sqrt(bytes / (format === "jpeg" ? 1.25 : 3.0)));
  const data = Buffer.alloc(edge * edge * 3);
  for (let at = 0; at < data.length; at += 65_536) crypto.getRandomValues(data.subarray(at, Math.min(data.length, at + 65_536)));
  const image = sharp(data, { raw: { width: edge, height: edge, channels: 3 } });
  await Bun.write(path, await (format === "jpeg" ? image.jpeg({ quality: 90, chromaSubsampling: "4:4:4" }) : image.png({ compressionLevel: 6 })).toBuffer());
  return path;
}

async function format(browser: Browser, kind: "jpeg" | "png") {
  const rows: Record<string, unknown>[] = [];
  for (const wanted of SIZES) {
    const path = await picture(kind, wanted), bytes = Bun.file(path).size;
    const pane = await session(browser, "en-US", `photo-${kind}-${wanted}`);
    const row: Record<string, unknown> = { fileBytes: bytes };
    try {
      await pane.open(join(folder, "pages.pdf"));
      await pane.page.waitForTimeout(4000);
      await (await uiControl(pane.page, "pdf-view-fit-page")).click();
      await pane.page.waitForTimeout(2000);
      const before = JSON.stringify(await pane.canvasHash()), seen = (await pane.notices()).length;
      const [chooser] = await Promise.all([pane.page.waitForEvent("filechooser", { timeout: 30_000 }), pane.act("insert-image", { page: "1", x: "150", y: "150", width: "300", height: "300" })]);
      const started = Date.now();
      await chooser.setFiles(path);
      for (const deadline = Date.now() + 90_000; JSON.stringify(await pane.canvasHash()) === before && (await pane.notices()).length === seen && Date.now() < deadline;) await pane.page.waitForTimeout(250);
      row.ms = Date.now() - started;
      await pane.page.waitForTimeout(5000);
      row.painted = JSON.stringify(await pane.canvasHash()) !== before;
      row.notices = (await pane.notices()).slice(seen).map(line => line.slice(0, 220));
      const file = await pane.save(`${kind}-${wanted}.pdf`, 180_000).then(saved => oracle("image", saved.path, path, "1"), error => ({ ok: false, output: String(error).slice(0, 200) }));
      row.savedUnchanged = file.ok;
      row.saved = file.ok ? undefined : file.output.slice(-240);
      await pane.showTab("pdf.object");
      row.stillTakesInput = await pane.insertText("After photo", "1").then(result => result.visible, () => false);
      await pane.shot(`${kind}-${wanted}`);
    } catch (error) {
      row.error = String(error).slice(0, 250);
    } finally { await pane.context.close(); }
    rows.push(row);
    console.log(`TIMING photo-${kind} ${JSON.stringify(row)}`);
    if (row.savedUnchanged !== true) break;
  }
  const taken = rows.filter(row => row.savedUnchanged === true).map(row => row.fileBytes as number);
  verdicts.push({ step: `${kind}: photographs go in unchanged up to ${SIZES.at(-1)} bytes`, pass: taken.length === SIZES.length, evidence: { largestTaken: taken.at(-1) ?? 0, rows } });
}

await runSteps(["jpeg", "png"], { jpeg: browser => format(browser, "jpeg"), png: browser => format(browser, "png") });
