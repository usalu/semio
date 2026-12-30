import { chromium } from "playwright";
import { readFile, mkdir, link, unlink } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const source = join(import.meta.dir, "energy-share.svg");
const destination = resolve("✏️s/🧑‍💻dev/🎭️variants/🔋️energy/🌐️site/share.png");
const browser = await chromium.launch({ channel: process.platform === "darwin" ? "chrome" : undefined });
try {
  const page = await browser.newPage({ viewport: { width: 1200, height: 675 }, deviceScaleFactor: 1 });
  await page.setContent(`<style>html,body{margin:0}</style>${await readFile(source, "utf8")}`);
  const bytes = await page.locator("svg").screenshot({ type: "png", animations: "disabled" });
  await mkdir(dirname(destination), { recursive: true });
  const staged = `${destination}.${process.pid}.tmp`;
  await Bun.write(staged, bytes);
  try {
    await link(staged, destination);
    console.log("Created Energy preview");
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
    console.log("Preserved existing Energy preview");
  } finally { await unlink(staged); }
} finally { await browser.close(); }
