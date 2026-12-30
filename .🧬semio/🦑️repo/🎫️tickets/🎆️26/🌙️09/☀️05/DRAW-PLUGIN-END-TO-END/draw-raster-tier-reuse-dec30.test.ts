import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import {Database} from "bun:sqlite";
import sharp from "sharp";

test("same decode tier cases match independent source dimensions",async()=>{
 const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🧪️tests/";
 const rows=JSON.parse(await readFile(base+"🔣️raster-reuse.json","utf8"));using db=new Database(":memory:");
 const query=db.query("select (case when ?1 or ?2>=max(?3,?4) then -1 else ?2 end)=(case when ?1 or ?5>=max(?3,?4) then -1 else ?5 end) as same");
 for(const row of rows){const input=await sharp({create:{width:row.width,height:row.height,channels:3,background:"#217fdf"}}).png().toBuffer();const actual=await sharp(input).metadata();expect([actual.width,actual.height]).toEqual([row.width,row.height]);const answer=query.get(+row.traced,row.baseline,row.width,row.height,row.requested) as {same:number};expect(Boolean(answer.same)).toBe(row.same);}
});
