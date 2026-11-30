/** 🖼️ Contact sheets of the styled axonometric views through the real engine: `model-3d.png` (default pose) and `model-3d-clip.png` (mid-instant of the default clip, adult and car). Rows = assets, columns = the six styles. */
import { existsSync, mkdirSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
const HERE = dirname(fileURLToPath(import.meta.url));
const S = resolve(HERE, "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
const L = (p: string): Promise<any> => import(join(S, p));
const { STYLE_IDS } = await L("🧬️schema/🟦️.ts");
const { DEFAULT_CATALOG_ROOT, loadCatalogFromFiles, loadStyles, readRendition } = await L("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
const { evaluate } = await L("🔨️modules/🧮️evaluation/🟦️.ts");
const { depict, textlessDepictionOptions, loadAxonometric } = await L("🔨️modules/🎨️depiction/🟦️.ts");
const { writeSvg } = await L("🔨️modules/📤️export/🖼️svg/🟦️.ts");
await loadAxonometric();
const ASSETS = ["standing-adult", "apple-tree", "domestic-cat", "cafe-chair", "city-car", "street-lamp"];
const styles = new Map<string, any>((await loadStyles(DEFAULT_CATALOG_ROOT)).map((e: any) => [e.style.id, e.style]));
const cat = await loadCatalogFromFiles(DEFAULT_CATALOG_ROOT, undefined, new Set(ASSETS));
const out = join(HERE, "🗑️generated", "model3d");
mkdirSync(out, { recursive: true });
mkdirSync(join(HERE, "🖼️approval"), { recursive: true });
const sel = { kind: "scale", scale: { denominator: 50 } } as const;
const cell = new Map<string, string>();
for (const slug of ASSETS) {
  const l = cat.loaded.find((x: any) => x.asset.id === slug);
  for (const id of STYLE_IDS) {
    const styling = id === "realistic" ? undefined : { style: styles.get(id), rendition: (await readRendition(l.categoryFolder, l.folder, id, DEFAULT_CATALOG_ROOT)).rendition };
    for (const clip of [false, true]) {
      if (clip && !["standing-adult", "city-car"].includes(slug)) continue;
      const c = clip ? l.asset.clips.find((k: any) => k.id === l.asset.presentation.defaultClip) ?? l.asset.clips[0] : undefined;
      const query = clip ? { kind: "clip", clip: c.id, timeS: c.durationS / 2 } : { kind: "pose", pose: l.asset.presentation.defaultPose };
      const key = `${clip ? "clip" : "pose"}|${slug}|${id}`;
      try {
        const state = evaluate(l.asset, query, sel, styling);
        const scene = depict(state, { ...textlessDepictionOptions(id, "light-solid", 50, "axonometric"), axonometric: { kind: "free", azimuthDeg: -35, elevationDeg: 20 }, marginMm: 3 }, {});
        const svg = writeSvg(scene);
        writeFileSync(join(out, `${slug}-${id}${clip ? "-clip" : ""}.svg`), svg);
        cell.set(key, svg);
      } catch (e) { cell.set(key, `<p style="color:red;font:12px sans-serif">${String((e as Error).message).slice(0, 160)}</p>`); console.log(key, "ERROR", (e as Error).message.slice(0, 200)); }
    }
  }
}
const chrome = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium"].find((c) => c && existsSync(c))!;
for (const clip of [false, true]) {
  const rows = ASSETS.filter((a) => !clip || ["standing-adult", "city-car"].includes(a));
  const sized = (svg: string) => svg.replace(/<svg ([^>]*?)width="[^"]*" height="[^"]*"/u, `<svg $1width="100%" height="100%"`);
  const html = `<html><body style="margin:0;background:#fff"><style>td{width:300px;height:300px;border:1px solid #ccc;padding:0}th{font:12px sans-serif}td svg{width:100%;height:100%}</style><table style="border-collapse:collapse"><tr><th></th>${STYLE_IDS.map((s: string) => `<th>${s}</th>`).join("")}</tr>${rows.map((a) => `<tr><th>${a}</th>${STYLE_IDS.map((s: string) => `<td>${sized(cell.get(`${clip ? "clip" : "pose"}|${a}|${s}`) ?? "")}</td>`).join("")}</tr>`).join("")}</table></body></html>`;
  const file = join(HERE, "🗑️generated", `sheet-3d${clip ? "-clip" : ""}.html`);
  writeFileSync(file, html);
  const png = join(HERE, "🖼️approval", `model-3d${clip ? "-clip" : ""}.png`);
  spawnSync(chrome, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${120 + 6 * 302},${40 + rows.length * 302}`, `file://${file}`], { stdio: "ignore" });
  console.log(png, existsSync(png));
}
