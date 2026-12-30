import {test,expect} from "bun:test";
import {readFile} from "node:fs/promises";
import sharp from "sharp";
import {Database} from "bun:sqlite";

test("raster-only cases preserve traced original dimensions",async()=>{
 const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🧪️tests/";
 const fixture=JSON.parse(await readFile(base+"🔣️selection.json","utf8"));const rows=JSON.parse(await readFile(base+"🔣️raster-only.json","utf8"));
 const png=Buffer.from(fixture.image.source.data,"base64"),native=(await sharp(png).metadata()).width!,screen=(await sharp(png).resize({width:2048,height:2048,fit:"inside",withoutEnlargement:true}).toBuffer({resolveWithObject:true})).info.width;
 expect([screen,native]).toEqual([2048,2050]);using db=new Database(":memory:");const q=db.query("select case when ?1 or ?2 then ?3 else ?4 end as width");
 for(const row of rows){const actual=[0,1].map(index=>(q.get(+row.traced,+row.selection.includes(index),native,screen) as {width:number}).width);expect(actual).toEqual(row.expected);}
});
