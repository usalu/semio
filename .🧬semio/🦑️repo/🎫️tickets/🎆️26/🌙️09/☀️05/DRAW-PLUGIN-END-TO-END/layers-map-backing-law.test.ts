/** 📏 Checks the staged map census against the logical-maximum overcharge. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {parsePatch,applyPatch} from "diff";
import {readFileSync} from "node:fs";
const dir=import.meta.dir,read=(path:string)=>readFileSync(path,"utf8");
const law=await Bun.file(new URL("layers-map-backing-law.json",import.meta.url)).json(),schema=await Bun.file(new URL("layers-map-backing-law.schema.json",import.meta.url)).json();
const patch=parsePatch(await Bun.file(new URL("layers-map-backing-candidate.patch",import.meta.url)).text());
const mapPath="🧰️framework/🔨️modules/🖱️ui/🧬️contract/🌱️values/🗺️fixed-map-and-bytes/🦀️.rs";
const censusPath="🧰️framework/🔨️modules/🖱️ui/🧠️runtime/🧱️primitives/📊️census/🦀️.rs";
function overlay(path:string){const entry=patch.find(x=>x.oldFileName===`a/${path}`);expect(entry).toBeDefined();const after=applyPatch(read(path),entry!);expect(after).not.toBe(false);return after as string;}
test("one entry is charged for its owned pages, not 32 logical slots",()=>{
 expect(new Ajv().validate(schema,law)).toBe(true);
 const source=read(mapPath),census=read(censusPath),map=overlay(mapPath),next=overlay(censusPath);
 expect(source).toContain("pub const fn capacity(&self) -> usize {\n        UI_FIXED_LIST_ITEMS");
 expect(map).toContain("self.entries.allocated_bytes()");
 const old="self.backing::<(ui_contract::UiText, ui_contract::UiText)>(values.capacity())";
 expect(census.split(old).length-1).toBe(2);expect(next.split(old).length-1).toBe(0);expect(next.split("self.owner(values.allocated_bytes())").length-1).toBe(2);
 const limits=JSON.parse(read("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📏️budget/🧬️schema/🔣️.json"));
 expect(limits.const.fixedListItems).toBe(law.mapLimit);expect(limits.const.textMaxBytes).toBe(law.textBytes);
 const text=read("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🔤️text/🦀️.rs");expect(text).toContain("len: u16");
 const db=new Database(":memory:");
 const calc=db.query("SELECT ? * (? + ?) * 2 * ? AS old_per_row, (? + ?) * ? AS modeled_per_row").get(law.mapLimit,law.textBytes,law.textLengthBytes,law.copies,law.pageBytes,law.modeledDirectoryBytes,law.copies) as {old_per_row:number,modeled_per_row:number};
 expect(calc.old_per_row).toBe(98688);expect(calc.modeled_per_row).toBe(13464);
 expect(law.rows*calc.modeled_per_row).toBeLessThan(law.ceiling);
 expect(law.observedUsage-law.rows*(calc.old_per_row-calc.modeled_per_row)).toBeLessThan(law.ceiling);
 const payloadFull=law.mapLimit*(law.textBytes+law.textLengthBytes)*2;
 expect((payloadFull+law.modeledDirectoryBytes)*law.copies).toBeGreaterThanOrEqual(calc.old_per_row);
 db.close();
});
