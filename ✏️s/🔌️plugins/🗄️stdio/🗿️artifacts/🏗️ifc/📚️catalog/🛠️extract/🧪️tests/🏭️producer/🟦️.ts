import {mkdtemp,readFile,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {inflateRawSync} from "node:zlib";
import {test,expect} from "bun:test";
import {parserOwnerHarnessV1} from "../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🪞️parser-projection/🧪️tests/🧰️owner-harness/🟦️.ts";
import {generateCatalog} from "../../📁️generate.ts";

const committed=fileURLToPath(new URL("../../../../🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🧬️schema/📚️catalog/",import.meta.url));

test("the producer reproduces the committed JSON and pack payload from the pinned source",async()=>{
 const out=await mkdtemp(join(tmpdir(),"ifc-catalog-"));
 try{
  const files={source:committed+"IFC2X3_TC1.exp",manifest:committed+"source.json",json:join(out,"catalog.json"),pack:join(out,"catalog.ifcpack")};
  await generateCatalog(files);
  expect(JSON.parse(await readFile(files.json,"utf8"))).toEqual(JSON.parse(await readFile(committed+"🔣️.json","utf8")));
  expect(inflateRawSync(await readFile(files.pack)).equals(inflateRawSync(await readFile(committed+"catalog.ifcpack")))).toBe(true);
 }finally{await rm(out,{recursive:true,force:true});}
},30000);

const owner=await parserOwnerHarnessV1(new URL("../../",import.meta.url));
test("the complete catalog producer compiles strictly",()=>{expect(owner.files).toHaveLength(5);expect(owner.diagnostics()).toEqual([]);},30000);
