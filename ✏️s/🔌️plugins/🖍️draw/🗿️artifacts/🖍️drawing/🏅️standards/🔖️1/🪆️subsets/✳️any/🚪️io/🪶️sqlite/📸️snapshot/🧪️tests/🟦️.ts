/** 🖍️ Independent Draw entities and complete source projection laws. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import pictures from "../../../../🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json";
import {createHash} from "node:crypto";

import {DRAW_SQLITE_SCHEMA,drawSnapshotToSqliteDatabase,drawSnapshotFromSqliteDatabase} from "../🟦️.ts";
import {binary64,parseBinary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {DrawingAssetsOwner} from "../../../../🧬️schema/🟦️.ts";
import {parseDrawingSnapshot} from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import type {DrawingSnapshot} from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
const stored=pictures.pictures[0]!,file=Buffer.from(stored.data,"base64");
const picture={width:stored.upright.width,height:stored.upright.height,mediaType:stored.mediaType as "image/png"|"image/jpeg",source:{kind:"inline" as const,hash:createHash("sha256").update(file).digest("hex"),data:stored.data}};
function snapshot(scalarWord?:Binary64):DrawingSnapshot{
 const lift=(value:number)=>scalarWord??binary64(value);
 const fields=(v:Record<string,any>,keys:readonly string[])=>Object.fromEntries(keys.map(key=>[key,lift(v[key])]));
 const color=(v:number[])=>v.map(lift);
 const layer=(v:any):any=>{const out:any={...v,opacity:lift(v.opacity),transform:fields(v.transform,["x","y","scaleX","scaleY","shear","rotation"]),attributes:{fillRule:v.attributes.fillRule}};const fill=v.attributes.fill,stroke=v.attributes.stroke;if(fill!==undefined)out.attributes.fill=fill.kind==='solid'?{kind:fill.kind,color:color(fill.color)}:{kind:fill.kind,...fields(fill,fill.kind==='linearGradient'?["x1","y1","x2","y2"]:["cx","cy","r"]),stops:fill.stops.map((s:any)=>({offset:lift(s.offset),color:color(s.color)}))};if(stroke!==undefined)out.attributes.stroke={...stroke,color:color(stroke.color),width:lift(stroke.width),...(stroke.dash===undefined?{}:{dash:stroke.dash.map(lift)})};
 switch(v.kind){case'shape':for(const[name,keys]of [["rect",["x","y","width","height"]],["ellipse",["cx","cy","rx","ry"]],["circle",["cx","cy","r"]],["line",["x1","y1","x2","y2"]]] as const)if(v[name]!==undefined)out[name]=fields(v[name],keys);if(v.polygon!==undefined)out.polygon={points:v.polygon.points.map(color)};break;
 case'path':out.segments=v.segments.map((p:any)=>{switch(p.kind){case'move':case'line':return{kind:p.kind,to:color(p.to)};case'quad':return{kind:p.kind,ctrl:color(p.ctrl),to:color(p.to)};case'cubic':return{kind:p.kind,ctrl1:color(p.ctrl1),ctrl2:color(p.ctrl2),to:color(p.to)};case'arc':return{kind:p.kind,...fields(p,["rx","ry","rotation"]),largeArc:p.largeArc,sweep:p.sweep,to:color(p.to)};case'close':return{kind:p.kind};}});break;
 case'text':Object.assign(out,fields(v,["x","y","size"]));break;case'image':Object.assign(out,fields(v,["width","height"]));break;case'group':out.children=v.children.map(layer);break;case'trace':out.params=fields(v.params,["threshold","simplifyEpsilon"]);break;}return out;};
 return parseDrawingSnapshot({...fixture.snapshot,assets:{"":picture,"!@/":picture},layers:fixture.snapshot.layers.map(layer),artboard:fields(fixture.snapshot.artboard,["width","height"])});
}
test("Draw asset map order matches native UTF-8 ordering and independent SQLite BINARY",async()=>{const s=snapshot();s.assets=DrawingAssetsOwner.fromEntriesCold([...fixture.assetKeyOrder].reverse().map(key=>[key,picture]as const));const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s));const db=Database.deserialize(bytes);const rows=db.query("SELECT key FROM draw_asset ORDER BY ordinal").all();expect(rows).toEqual(fixture.assetKeyOrder.map(key=>({key})));expect(rows).toEqual(db.query("SELECT key FROM draw_asset ORDER BY key COLLATE BINARY").all());db.close();});
test("the Rust reader's table list names every table of the schema with the column count SQLite reports",async()=>{
 const db=new Database(":memory:");db.exec(DRAW_SQLITE_SCHEMA);
 const columns=Object.fromEntries((db.query("SELECT m.name AS name,count(*) AS n FROM sqlite_master AS m JOIN pragma_table_info(m.name) WHERE m.type='table' GROUP BY m.name").all() as {name:string;n:number}[]).map(row=>[row.name,row.n]));
 db.close();
 const source=await Bun.file(new URL("../🦀️.rs",import.meta.url)).text(),at=source.indexOf("const TABLES:"),list=source.slice(at,source.indexOf("];",at));
 expect(Object.fromEntries([...list.matchAll(/\("(draw_[a-z_]+)",(\d+)\)/g)].map(row=>[row[1]!,Number(row[2])]))).toEqual(columns);
 expect(Number(list.match(/usize\);(\d+)\]/)![1])).toBe(Object.keys(columns).length);
});

test("Draw neutral schema and independent SQLite tables",()=>{const db=new Database(":memory:");db.exec(DRAW_SQLITE_SCHEMA);expect(db.query("SELECT count(*) AS n FROM sqlite_master WHERE type='table'").get()).toEqual({n:38});expect(db.query("PRAGMA foreign_key_list(draw_segment_arc)").all().length).toBe(4);db.close();});
test("Draw all seven layer variants, six paths, three fills and independent optional shapes",async()=>{const s=snapshot(),database=await drawSnapshotToSqliteDatabase(s);const bytes=await exportSqliteDatabase(database);const db=Database.deserialize(bytes);expect(db.query("SELECT kind FROM draw_layer ORDER BY id").all()).toEqual([{kind:"shape"},{kind:"path"},{kind:"text"},{kind:"image"},{kind:"group"},{kind:"group"},{kind:"boolean"},{kind:"trace"}]);expect(db.query("SELECT kind FROM draw_segment ORDER BY ordinal").all()).toEqual(["move","line","quad","cubic","arc","close"].map(kind=>({kind})));expect(db.query("SELECT width,height,media_type,kind,hash,byte_size,data FROM draw_asset WHERE key='' ").get()).toEqual({width:picture.width,height:picture.height,media_type:picture.mediaType,kind:"inline",hash:picture.source.hash,byte_size:file.length,data:new Uint8Array(file)});expect(db.query("SELECT isolation FROM draw_group ORDER BY id").all()).toEqual([{isolation:1},{isolation:0}]);expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);db.close();expect(await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(s);});
test("Draw independent relational edits and orphan rejection",async()=>{const database=await drawSnapshotToSqliteDatabase(snapshot());const db=Database.deserialize(await exportSqliteDatabase(database));db.exec("UPDATE draw_text SET content='independent SQL edit'; UPDATE draw_asset SET hash='edited';");const restored=await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())));expect((restored.layers[2] as Extract<DrawingSnapshot["layers"][number],{kind:"text"}>).content).toBe("independent SQL edit");expect(restored.assets['!@/']!.source).toEqual({...picture.source,hash:"edited"});db.exec("INSERT INTO draw_boolean_child VALUES(999,999,0,'orphan')");await expect(drawSnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();db.close();});
test("Draw actual caller ceilings and interior row traversal cancellation",async()=>{const s=snapshot(),path=s.layers[1]!;if(path.kind!=="path")throw Error("neutral path");s.layers=[{...path,segments:Array.from({length:fixture.intrinsicSamples/2},()=>({kind:"line" as const,to:[binary64(0),binary64(1)] as [Binary64,Binary64]}))}];await expect(drawSnapshotToSqliteDatabase(s,{maxRows:1})).rejects.toThrow();await expect(drawSnapshotToSqliteDatabase(s,{maxValueBytes:1})).rejects.toThrow();let projected=false;const projectController=new AbortController();await expect(drawSnapshotToSqliteDatabase(s,{signal:projectController.signal,onProgress:p=>{if(p.phase==='projectSnapshot'&&p.completed>=fixture.cancelAfter){projected=true;projectController.abort();return;}return true;}})).rejects.toThrow();expect(projected).toBe(true);const database=await drawSnapshotToSqliteDatabase(s);let restored=false;const reconstructController=new AbortController();await expect(drawSnapshotFromSqliteDatabase(database,{signal:reconstructController.signal,onProgress:p=>{if(p.phase==='reconstructSnapshot'&&p.completed>=fixture.cancelAfter){restored=true;reconstructController.abort();return;}return true;}})).rejects.toThrow();expect(restored).toBe(true);});
test("Draw ordered deep group forest without recursive SQL traversal",async()=>{const s=snapshot(),template=s.layers[4]!;if(template.kind!=="group")throw Error("neutral group");let layer={...template,children:[] as DrawingSnapshot["layers"]};for(let i=0;i<fixture.depth;i++)layer={...template,id:String(i),children:[layer]};s.layers=[layer];const restored=await drawSnapshotFromSqliteDatabase(await drawSnapshotToSqliteDatabase(s));let cursor=restored.layers[0]!,count=0;while(cursor.kind==="group"&&cursor.children.length){cursor=cursor.children[0]!;count++;}expect(count).toBe(fixture.depth);});


test("Draw raw Binary64 words remain exact through its owning parser and independent SQLite",async()=>{for(const word of fixture.ieeeWords){const value=parseBinary64({bits:BigInt('0x'+word)}),s=snapshot(value);const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s)),db=Database.deserialize(bytes);const words=db.query("SELECT printf('%016llx',bits) AS bits FROM draw_scalar ORDER BY id").all();expect(words.length).toBeGreaterThan(100);expect(words.every((row:any)=>row.bits===word)).toBe(true);db.close();const restored=await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes));expect(restored).toEqual(s);expect(parseDrawingSnapshot(restored)).toEqual(s);}});

test("Draw typography words round-trip through independent SQLite",async()=>{const s=snapshot(),layer=s.layers.find(layer=>layer.kind==="text");if(!layer||layer.kind!=="text")throw Error("text fixture required");layer.typography={align:"center",boxWidth:binary64(120),lineHeight:binary64(1.5),letterSpacing:binary64(2),italic:true,weight:binary64(700)};const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s)),db=Database.deserialize(bytes);expect(db.query("SELECT align,italic,weight FROM draw_text").get()).toEqual({align:"center",italic:1,weight:700});db.close();expect(await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(s);});

test("Draw pattern fill and stroke opacity round-trip through independent SQLite",async()=>{
 for(const row of fixture.patternOpacityCases){
  const s=snapshot(),layer=s.layers[0]!;
  const pattern=(opacity:number|null)=>({kind:"pattern" as const,asset:"",width:binary64(2),height:binary64(3),transform:[1,0,0,1,0,0].map(binary64) as [Binary64,Binary64,Binary64,Binary64,Binary64,Binary64],...(opacity===null?{}:{opacity:binary64(opacity)})});
  layer.attributes.fill=pattern(row.fill);layer.attributes.stroke!.paint=pattern(row.stroke);
  const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s)),db=Database.deserialize(bytes);
  const values=db.query("SELECT f.target, s.value FROM draw_fill f JOIN draw_fill_pattern p ON p.id=f.id LEFT JOIN draw_scalar s ON s.id=p.opacity ORDER BY f.target").all();
  expect(values).toEqual([{target:"fill",value:row.fill},{target:"stroke",value:row.stroke}]);
  db.close();expect(await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(s);
 }
});

test("Draw pattern opacity preserves every neutral Binary64 word",async()=>{
 for(const word of fixture.ieeeWords){
  const s=snapshot(),layer=s.layers[0]!,opacity=parseBinary64({bits:BigInt("0x"+word)});
  const paint={kind:"pattern" as const,asset:"",width:binary64(2),height:binary64(3),transform:[1,0,0,1,0,0].map(binary64) as [Binary64,Binary64,Binary64,Binary64,Binary64,Binary64],opacity};
  layer.attributes.fill=paint;layer.attributes.stroke!.paint=paint;
  const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s)),db=Database.deserialize(bytes);
  const rows=db.query("SELECT printf('%016llx',s.bits) AS bits FROM draw_fill_pattern p JOIN draw_scalar s ON s.id=p.opacity ORDER BY p.id").all();
  expect(rows).toEqual([{bits:word},{bits:word}]);db.close();
  expect(await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(s);
 }
});

test("WebP MIME and original bytes survive SQLite projection and reconstruction",async()=>{const s=snapshot();const bytes=Uint8Array.of(82,73,70,70,4,0,0,0,87,69,66,80);const asset={width:1,height:1,mediaType:"image/webp" as const,source:{kind:"inline" as const,hash:createHash("sha256").update(bytes).digest("hex"),data:Buffer.from(bytes).toString("base64")}};s.assets=DrawingAssetsOwner.fromEntriesCold([["webp",asset]]);const output=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(s));const db=Database.deserialize(output);expect(db.query("SELECT media_type,data FROM draw_asset WHERE key='webp'").get()).toEqual({media_type:"image/webp",data:bytes});db.close();const restored=await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(output));expect(restored.assets.webp).toEqual(asset);});
