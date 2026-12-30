import type { Browser } from "playwright";
import { createRequire } from "node:module";
import { join } from "node:path";
import { fixtures, reload, root, runSteps, session, uiControl, verdicts } from "../../journey-kit.ts";
import { build, folder, oracle, photos } from "../../wave3-fixtures.ts";

/** 👣️ One small picture inserted step by step, a screenshot after each, then saved and read with pypdf. Steps: `jpg`, `png` (80 x 80 pixels) or a made file of `sizes.ts` such as `jpg-2`.
 * Usage: `PDF_PANE_URL=<address> sh run-one.sh <name> WAVE-4/photos/by-hand jpg png` from the ticket folder. */
await build();
const sharp = createRequire(join(root, "package.json"))("sharp") as typeof import("sharp");

async function byHand(browser: Browser, step_: string) {
  const [kind, size] = step_.split("-") as ["jpg" | "png", string | undefined];
  const file = size === undefined ? join(fixtures, `by-hand.${kind}`) : join(fixtures, "photo-sizes", `${step_}.${kind}`);
  const source = sharp(photos.quadrants).resize(80, 80);
  if (size === undefined) await Bun.write(file, await (kind === "jpg" ? source.jpeg({ quality: 90 }) : source.png()).toBuffer());
  const pane = await session(browser, "en-US", `by-hand-${step_}`);
  const seen: string[] = [];
  const step = async (name: string) => {
    await pane.page.waitForTimeout(3000);
    await pane.shot(`${step_}-${name}`);
    const notices = await pane.notices();
    console.log(`${step_} ${name}: ${JSON.stringify(notices.slice(seen.length))}`);
    seen.push(...notices.slice(seen.length));
  };
  try {
    await pane.open(join(folder, "pages.pdf"));
    await step("1-opened");
    await (await uiControl(pane.page, "pdf-view-fit-page")).click();
    await step("2-fitted");
    const chooser = pane.page.waitForEvent("filechooser", { timeout: 30_000 });
    await pane.act("insert-image", { page: "1", x: "150", y: "150", width: "300", height: "300" });
    const picker = await chooser;
    await step("3-chooser");
    await picker.setFiles(file);
    await step("4-chosen");
    await pane.page.waitForTimeout(15_000);
    await step("5-later");
    const saved = await pane.save(`by-hand-${step_}.pdf`, 180_000);
    const read = oracle("image", saved.path, file, "1");
    verdicts.push({ step: `${step_}: the saved file holds the picture`, pass: read.ok, evidence: { reader: read.output, bytes: Bun.file(file).size, saved: saved.path, faults: pane.faults.slice(0, 6) } });
    console.log(`${step_} reader: ${read.output.slice(0, 600)}`);
    if (!read.ok) return;
    const check = async (name: string, count: string) => {
      const result = oracle("image", (await pane.save(`by-hand-${step_}-${name}.pdf`, 180_000)).path, file, count);
      verdicts.push({ step: `${step_}: ${name}`, pass: result.ok, evidence: { reader: result.output.slice(0, 600) } });
      console.log(`${step_} ${name}: ${result.ok}`);
    };
    await pane.press("undo");
    await step("6-undone");
    await check("undone", "0");
    await pane.press("redo");
    await step("7-redone");
    await check("redone", "1");
    await pane.page.waitForTimeout(5000);
    await reload(pane.page);
    await step("8-reloaded");
    await check("reloaded", "1");
  } finally {
    await pane.context.close();
  }
}

const steps = Object.fromEntries(process.argv.slice(2).map(name => [name, (browser: Browser) => byHand(browser, name)]));
await runSteps(Object.keys(steps), steps);
