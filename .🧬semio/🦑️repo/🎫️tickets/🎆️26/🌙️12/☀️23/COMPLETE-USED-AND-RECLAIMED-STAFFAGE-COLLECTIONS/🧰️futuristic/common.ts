/** 🧰 Shared loading of the futuristic roll-out tools: the staffage modules, the futuristic style, one asset and its rendition, and the rasteriser. */
import { existsSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const HERE = dirname(fileURLToPath(import.meta.url));
export const S = resolve(HERE, "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage");
export const GENERATED = resolve(HERE, "../🗑️generated/futuristic");
export const load = (path: string): Promise<any> => import(join(S, path));

export function flagsOf(argv: readonly string[]): { readonly flags: Map<string, string>; readonly rest: string[] } {
  const flags = new Map<string, string>();
  const rest: string[] = [];
  for (let i = 2; i < argv.length; i++) {
    if (argv[i]!.startsWith("--")) flags.set(argv[i]!.slice(2), argv[++i] ?? "");
    else rest.push(argv[i]!);
  }
  return { flags, rest };
}

export async function futuristic(): Promise<{ style: any }> {
  const { loadStyles } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const style = structuredClone((await loadStyles()).map((entry: any) => entry.style).find((entry: any) => entry.id === "futuristic"));
  return { style };
}

export async function assetOf(slug: string): Promise<{ asset: any; rendition: any }> {
  const { loadCatalogFromFiles, readRendition } = await load("🔨️modules/🗂️catalog/📥️files/🟦️.ts");
  const loaded = (await loadCatalogFromFiles(undefined, undefined, new Set([slug]))).loaded.find((entry: any) => entry.asset.id === slug);
  if (loaded === undefined) throw new Error(`unknown asset "${slug}" / unbekanntes Asset "${slug}"`);
  const document = await readRendition(loaded.categoryFolder, loaded.folder, "futuristic");
  if (document === null) throw new Error(`no futuristic rendition of "${slug}" / keine Futuristic-Wiedergabe von "${slug}"`);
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
