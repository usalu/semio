/** 🧰 Shared loading of the aquarell roll-out tools: the staffage modules, the aquarell style (with the proposed pens of `🎚️aquarell-scale-rules.md` patched in for the scales the registry does not carry yet), one asset and its rendition, and the rasteriser. */
import { existsSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const HERE = dirname(fileURLToPath(import.meta.url));
export const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
export const GENERATED = resolve(HERE, "../🗑️generated/aquarell");
export const load = (path: string): Promise<any> => import(join(S, path));
export const PROPOSED_PENS: Record<string, unknown> = {
  "100": { body: 0.18, detail: 0.13, texture: 0.1, glazing: 0.1, ground: 0.13 },
  "200": { body: 0.15, detail: 0.1, texture: 0.1, glazing: 0.1, ground: 0.13 },
  "500": { body: 0.13, detail: 0.1, texture: 0.1, glazing: 0.1, ground: 0.1 },
};

export function flagsOf(argv: readonly string[]): { readonly flags: Map<string, string>; readonly rest: string[] } {
  const flags = new Map<string, string>();
  const rest: string[] = [];
  for (let i = 2; i < argv.length; i++) {
    if (argv[i]!.startsWith("--")) flags.set(argv[i]!.slice(2), argv[++i] ?? "");
    else rest.push(argv[i]!);
  }
  return { flags, rest };
}

export async function aquarell(): Promise<{ style: any; patched: string[] }> {
  const { loadStyles } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const style = structuredClone((await loadStyles()).map((entry: any) => entry.style).find((entry: any) => entry.id === "aquarell"));
  const patched = Object.keys(PROPOSED_PENS).filter((scale) => style.pens[scale] === undefined);
  for (const scale of patched) style.pens[scale] = PROPOSED_PENS[scale];
  return { style, patched };
}

export async function assetOf(slug: string): Promise<{ asset: any; rendition: any }> {
  const { loadCatalogFromFiles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const loaded = (await loadCatalogFromFiles(undefined, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
  if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
  const document = await readRendition(loaded.categoryFolder, loaded.folder, "aquarell");
  if (document === null) throw new Error(`no aquarell rendition of "${slug}" / keine Aquarell-Wiedergabe von "${slug}"`);
  return { asset: loaded.asset, rendition: document.rendition };
}

const CHROME = [process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser", "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe", "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe"].filter((c): c is string => c !== undefined && c !== "").find((c) => existsSync(c));

export function raster(svg: string, png: string, width: number, height: number, background = "#ffffff"): void {
  if (CHROME === undefined) throw new Error("no Chrome found, set CHROME / kein Chrome gefunden, CHROME setzen");
  const file = png.replace(/\.png$/u, ".html");
  writeFileSync(file, `<html><body style="margin:0;background:${background}">${svg}</body></html>`);
  const run = spawnSync(CHROME, ["--headless=new", "--disable-gpu", "--hide-scrollbars", `--screenshot=${png}`, `--window-size=${Math.ceil(width)},${Math.ceil(height)}`, `file://${file.startsWith("/") ? "" : "/"}${file.split("\\").join("/")}`], { stdio: "ignore" });
  if (run.status !== 0 || !existsSync(png)) throw new Error(`rasterising ${png} failed / Rastern von ${png} fehlgeschlagen`);
}
