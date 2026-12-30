import { test, expect } from "bun:test";
import { readFileSync, existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
const root="✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/";
test("one scene mount owns the bilingual labels within the authored source", () => {
 const scene=root+"🧬️schema/🧾️domain/🎬️runtime/📦️packages/🦀️rust/🦀️.rs";
 const text=readFileSync(scene,"utf8"), path=text.match(/#\[path = "([^"]+terminology\/🦀️.rs)"\]/u)?.[1];
 expect(path).toBeDefined(); const file=resolve(dirname(scene),path!); expect(existsSync(file)).toBe(true);
 const labels=readFileSync(file,"utf8");
 for(const row of [["window_curated","Curated","Kuratiert"],["window_preview","Preview","Vorschau"],["empty_stock","No stock yet","Noch kein Bestand"]]) {
   const line=labels.split("\n").find(line=>line.trimStart().startsWith(row[0]+":"));
   expect(line).toContain(`native_en "${row[1]}"`); expect(line).toContain(`native_de "${row[2]}"`); expect(line).toContain(`reuse_en "${row[1]}"`); expect(line).toContain(`reuse_de "${row[2]}"`);
 }
 const mirror=readFileSync(root+"🧬️schema/🧾️domain/📦️packages/🦀️rust/🪞️mirror/🦀️.rs","utf8"); expect(mirror).not.toContain("pub mod terminology");
 const cargo=readFileSync(dirname(scene)+"/Cargo.toml","utf8"); const locale=cargo.match(/semio-ui-locale = \{ path = "([^"]+)"/u)?.[1]; expect(locale).toBeDefined(); expect(existsSync(resolve(dirname(scene),locale!,"Cargo.toml"))).toBe(true);
});
