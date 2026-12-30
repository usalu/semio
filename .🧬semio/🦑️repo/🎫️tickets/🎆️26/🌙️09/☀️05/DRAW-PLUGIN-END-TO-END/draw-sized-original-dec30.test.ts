import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {createHash} from "node:crypto";
import sharp from "sharp";

test("the shared original preserves the neutral file and decoded pixels",async()=>{
 const path="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json";
 const fixture=JSON.parse(await readFile(path,"utf8"));const row=fixture.pictures.find((x:{name:string})=>x.name==="png-palette");
 const source=Buffer.from(row.data,"base64"),singleCopy=Buffer.from(source);expect(singleCopy.equals(source)).toBe(true);expect(createHash("sha256").update(singleCopy).digest("hex")).toBe(createHash("sha256").update(source).digest("hex"));
 const decoded=await sharp(singleCopy).ensureAlpha().raw().toBuffer({resolveWithObject:true});expect([decoded.info.width,decoded.info.height]).toEqual([row.upright.width,row.upright.height]);expect([...decoded.data]).toEqual(row.upright.pixels);
});
