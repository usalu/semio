import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
import {Database} from "bun:sqlite";

test("raster reuse cases preserve the independently decoded lane",async()=>{
 const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/";
 const rows=JSON.parse(await readFile(base+"🧵️mounted/🖼️candidate-assets/🧪️tests/🔣️reuse.json","utf8"));const asset=JSON.parse(await readFile(base+"🖼️asset/🧪️tests/🔣️.json","utf8"));
 const [id,uri]=asset.rasterSources[0];const decoded=await sharp(Buffer.from(uri.split(",")[1],"base64")).ensureAlpha().raw().toBuffer();expect([...decoded]).toEqual(asset.original);expect(id).toBe(asset.id);
 using db=new Database(":memory:");const sql=db.query("select (?1 and ?2 and ?3) as reuse");for(const row of rows){const result=sql.get(+row.sameOrdinal,+row.sameId,+row.sameOwner) as {reuse:number};expect(Boolean(result.reuse)).toBe(row.expected);}
});
