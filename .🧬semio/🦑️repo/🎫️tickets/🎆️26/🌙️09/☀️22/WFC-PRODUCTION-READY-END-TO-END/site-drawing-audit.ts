import { readdir, readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parseSiteDrawingV1, siteGlyphV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🖼️drawing/🟦️.ts";
const variants = resolve(import.meta.dir, "../../../../../../../✏️s/🧑‍💻dev/🎭️variants"), problems: string[] = []; let sites = 0, drawings = 0;
for (const name of await readdir(variants)) {
  const root = join(variants, name, "🌐️site"); let site: any;
  try { site = JSON.parse(await readFile(join(root, "🔣️.json"), "utf8")); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") continue; throw error; }
  sites++; for (const editor of site.editors) try { siteGlyphV1(editor.glyph); } catch (error) { problems.push(name + ": " + String(error)); }
  for (const file of new Set<string>([site.icon, ...site.editors.map((row: any) => row.picture)])) { try { parseSiteDrawingV1(await readFile(join(root, file), "utf8"), file); drawings++; } catch (error) { problems.push(name + ": " + String(error)); } }
}
console.log(JSON.stringify({ sites, drawings, problems })); if (problems.length) process.exitCode = 1;
