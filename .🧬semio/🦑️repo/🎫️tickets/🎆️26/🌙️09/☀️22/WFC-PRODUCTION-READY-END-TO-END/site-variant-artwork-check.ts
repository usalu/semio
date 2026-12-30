import { readFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { resolve, join } from "node:path";
import { strict as assert } from "node:assert";
import { JSDOM } from "jsdom";
import { Database } from "bun:sqlite";
import { parseSiteDrawingV1, siteGlyphV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🖼️drawing/🟦️.ts";
import cases from "./site-variant-artwork.json" with { type:"json" };
const root=resolve(import.meta.dir,"../../../../../../../✏️s/🧑‍💻dev/🎭️variants"), keys=["d","x","y","x1","x2","y1","y2","cx","cy","r","rx","ry","width","height","points","transform"], db=new Database(":memory:");
for(const row of cases){
 const dir=join(root,row.variant,"🌐️site"),site=JSON.parse(await readFile(join(dir,"🔣️.json"),"utf8"));
 assert.equal(site.editors.length,1); assert.equal(site.editors[0].glyph,row.glyph); siteGlyphV1(row.glyph);
 const source=await readFile(join(dir,row.art),"utf8");parseSiteDrawingV1(source,row.art);
 const doc=new JSDOM(source,{contentType:"image/svg+xml"}).window.document;
 const nodes=[...doc.querySelectorAll("g,path,rect,circle,ellipse,line,polyline,polygon")].map(n=>[n.localName,keys.filter(k=>n.hasAttribute(k)).map(k=>[k,n.getAttribute(k)])]);
 const digest=createHash("sha256").update(JSON.stringify([doc.documentElement.getAttribute("viewBox"),nodes])).digest("hex");assert.equal(digest,row.geometrySha256,row.variant);
 assert.equal((db.query("select count(*) as n from json_each(?) where value=?").get(JSON.stringify(cases.map(x=>x.glyph)),row.glyph) as {n:number}).n,1);
}
db.close();console.log(`${cases.length} site glyphs and original geometry verified with jsdom and SQLite`);
