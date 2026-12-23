import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import fixture from"./🧫️fixtures/🔣️.json";
import{wfc2dSnapshotToSqliteDatabase,wfc2dSnapshotFromSqliteDatabase,WFC2D_SQLITE_SCHEMA}from"../🟦️.ts";
import type{Wfc2dSnapshot,Wfc2dTileMedia,Wfc2dPathSegment}from"../../../../🧬️schema/📸️snapshot/🟦️.ts";
import{wfc2dSolverFromText,wfc2dSolverToText}from"../../../../🧬️schema/📸️snapshot/🟦️.ts";
import{exportSqliteDatabase,importSqliteDatabase}from"@semio-tech/framework/io/sqlite-snapshot";
import type{Binary64} from "@semio-tech/framework/value/ieee754";
const bits=(v:string):Binary64=>({bits:BigInt('0x'+v)}),point=(v:readonly string[]):readonly[Binary64,Binary64]=>[bits(v[0]!),bits(v[1]!)];
function state():Wfc2dSnapshot{return{schema:fixture.schema,seed:BigInt(fixture.seed),solver:wfc2dSolverFromText(fixture.solver),tiles:fixture.tiles.map(t=>{const m=t.media;let media:Wfc2dTileMedia;if(m.kind==='Empty')media='Empty';else if(m.kind==='Bitmap')media={Bitmap:{width:m.width!,height:m.height!,palette:m.palette!,pixels:m.pixels!}};else if(m.kind==='Image')media={Image:{child:{childId:m.childId!,target:m.target!}}};else media={Vector:{paths:m.paths!.map(p=>({strokeWidth:bits(p.strokeWidthBits),...(p.fill?{fill:p.fill}:{}),...(p.stroke?{stroke:p.stroke}:{}),segments:p.segments.map((s):Wfc2dPathSegment=>{switch(s.kind){case'Close':return'Close';case'Move':return{Move:{to:point(s.toBits!)}};case'Line':return{Line:{to:point(s.toBits!)}};case'Quad':return{Quad:{to:point(s.toBits!),ctrl:point(s.ctrlBits!)}};case'Cubic':return{Cubic:{to:point(s.toBits!),ctrl1:point(s.ctrl1Bits!),ctrl2:point(s.ctrl2Bits!)}};default:throw Error('fixture command');}})}))}};return{id:t.id,...(t.label===undefined?{}:{label:t.label}),weight:bits(t.weightBits),media};}),slots:fixture.slots.map(s=>({id:s.id,x:bits(s.xBits),y:bits(s.yBits),width:bits(s.widthBits),height:bits(s.heightBits),...(s.pinnedTileId===undefined?{}:{pinnedTileId:s.pinnedTileId}),...(s.allowedTileIds===undefined?{}:{allowedTileIds:s.allowedTileIds})})),edges:fixture.edges,rules:fixture.rules};}
test('wfc2d full media/point words, optional pin and relation states',async()=>{const s=state(),d=await wfc2dSnapshotToSqliteDatabase(s),bytes=await exportSqliteDatabase(d);expect(await wfc2dSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(s);const db=Database.deserialize(bytes);expect(db.query('PRAGMA integrity_check').get()).toEqual({integrity_check:'ok'});expect(db.query('PRAGMA foreign_key_check').all()).toEqual([]);expect(db.query('SELECT kind FROM wfc2d_segment ORDER BY ordinal').all()).toEqual(['Move','Line','Quad','Cubic','Close'].map(kind=>({kind})));expect(db.query('SELECT s.authored_id AS slot,t.authored_id AS tile FROM wfc2d_slot s JOIN wfc2d_tile t ON pinned_tile_id=t.authored_id').get()).toEqual({slot:'box',tile:''});expect(db.query('SELECT tile_id FROM wfc2d_slot_allowed_tile ORDER BY ordinal').all()).toEqual([{tile_id:''},{tile_id:'bitmap'}]);expect(db.query('SELECT relation FROM wfc2d_rule ORDER BY ordinal').all()).toEqual([{relation:null},{relation:''},{relation:'above 世界'}]);db.query("UPDATE wfc2d_path_color SET red=7 WHERE role='stroke'").run();const edited=await wfc2dSnapshotFromSqliteDatabase(await importSqliteDatabase(db.serialize()));const media=edited.tiles[2]!.media;if(typeof media==='string'||!('Vector'in media))throw Error('media');expect(media.Vector.paths[0]!.stroke!.r).toBe(7);db.close();const schema=new Database(':memory:');schema.exec(WFC2D_SQLITE_SCHEMA);expect(schema.query('SELECT name,sql FROM sqlite_schema ORDER BY name').all()).toEqual(d.tables.map(t=>({name:t.name,sql:t.sql})).sort((a,b)=>a.name.localeCompare(b.name)));schema.close();});
test('wfc2d invalid graph/path shape/width/IEEE and admission',async()=>{const d=await wfc2dSnapshotToSqliteDatabase(state());for(let i=0;i<8;i++){const m={tables:d.tables.map(t=>({...t,rows:t.rows.map(r=>({...r,values:[...r.values]}))}))},table=(name:string)=>m.tables.find(t=>t.name===name)!;switch(i){case 0:table('wfc2d_rule').rows[0]!.values[4]=999n;break;case 1:table('wfc2d_segment').rows[0]!.values[2]=99n;break;case 2:table('wfc2d_path_color').rows[0]!.values[2]='unknown';break;case 3:table('wfc2d_palette').rows[0]!.values[3]=-1n;break;case 4:table('wfc2d_segment').rows[4]!.values[4]=1;break;case 5:table('wfc2d_slot_edge').rows[0]!.values[5]=999n;break;case 6:table('wfc2d_slot').rows[0]!.values[8]=999n;break;default:table('wfc2d_slot').rows[0]!.values[9]=1n;}await expect(wfc2dSnapshotFromSqliteDatabase(m)).rejects.toThrow();}const cancel=new AbortController();await expect(wfc2dSnapshotToSqliteDatabase(state(),{signal:cancel.signal,onProgress:()=>cancel.abort()})).rejects.toThrow();await expect(wfc2dSnapshotFromSqliteDatabase(d,{maxValueBytes:4})).rejects.toThrow();});

import {binary64} from "@semio-tech/framework/value/ieee754";
import{applyWfc2dMutation,wfc2dInverse,parseDragSlots,wfc2dDiff}from"../../../../🧬️schema/🧬️mutations/🟦️.ts";
import{document as terrain}from"../../../../📚️examples/🗺️terrain-ring/🟦️.ts";
import{document as corridor}from"../../../../📚️examples/🚪️two-room-corridor/🟦️.ts";
import{document as ring}from"../../../../📚️examples/🔷️hex-ring/🟦️.ts";
import{document as strip}from"../../../../📚️examples/🧱️wall-roof-facade-strip/🟦️.ts";
test('wfc2d owned mutations, inverse and four authored example consumers',async()=>{const before=corridor(),mutation={DragSlots:parseDragSlots({targets:['corridor'],dx:3,dy:-2})},after=applyWfc2dMutation(mutation,before);expect(after.slots[0]!.x).toEqual(binary64(5));let restored=after;for(const op of wfc2dInverse(mutation,before))restored=applyWfc2dMutation(op,restored);expect(restored).toEqual(before);const seed=applyWfc2dMutation({ChangeSeed:{seed:18446744073709551615n}},before);expect(seed.seed).toBe(18446744073709551615n);expect(wfc2dDiff({ChangeTileMedia:{tileId:'corridor',media:before.tiles[0]!.media}},before).messages).toEqual([{level:'warning',code:'mutation.no-op'}]);for(const make of[terrain,corridor,ring,strip]){const owned=make(),bytes=await exportSqliteDatabase(await wfc2dSnapshotToSqliteDatabase(owned));expect(await wfc2dSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(owned);}});

test("wfc2d authored duplicate and unresolved identities remain literal owned state",async()=>{for(const case_ of fixture.literalIdentityStates){const original=structuredClone(state()),source:Wfc2dSnapshot={...original,tiles:original.tiles.map(tile=>({...tile,id:case_.tileId})),slots:original.slots.map(slot=>({...slot,id:case_.slotId,pinnedTileId:case_.pinTileId})),rules:original.rules.map(rule=>({...rule,id:case_.ruleId,tileAId:case_.tileAId,tileBId:case_.tileBId})),edges:original.edges.map(edge=>({...edge,id:case_.edgeId,fromSlotId:case_.fromSlotId,toSlotId:case_.toSlotId}))};const db=Database.deserialize(await exportSqliteDatabase(await wfc2dSnapshotToSqliteDatabase(source)));try{expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT authored_id,pinned_tile_id FROM wfc2d_slot ORDER BY ordinal").all()).toEqual(source.slots.map(()=>({authored_id:case_.slotId,pinned_tile_id:case_.pinTileId})));expect(db.query("SELECT authored_id,from_slot_id,to_slot_id FROM wfc2d_slot_edge ORDER BY ordinal").all()).toEqual(source.edges.map(()=>({authored_id:case_.edgeId,from_slot_id:case_.fromSlotId,to_slot_id:case_.toSlotId})));expect(await wfc2dSnapshotFromSqliteDatabase(await importSqliteDatabase(db.serialize()))).toEqual(source);}finally{db.close();}}});

import{verifyBitmapSqlite}from"@semio-tech/wfc-js/sqlite/bitmap/testing";
test("wfc2d canonical per-pixel edits and complete intermediate literal states",async()=>{
 const bitmap=(source:ReturnType<typeof state>)=>{const media=source.tiles[1]!.media;if(typeof media==="string"||!("Bitmap"in media))throw Error("expected authored bitmap");return media.Bitmap;};
 await verifyBitmapSqlite("wfc2d",value=>{const source=state(),prior=bitmap(source);return{...source,tiles:source.tiles.map((tile,index)=>index===1?{...tile,media:{Bitmap:{width:value.width,height:value.height,palette:prior.palette,pixels:value.text}}}:tile)};},bitmap,wfc2dSnapshotToSqliteDatabase,wfc2dSnapshotFromSqliteDatabase);
});

import AjvRaster from "ajv";
import {PNG} from "pngjs";
import raster from "../../../../🧪️tests/🧫️fixtures/🎨️raster/🔣️.json";

test("wfc2d raster clamps palette components and retains transparent unknown indices",()=>{
 
 expect(raster["width"]).toEqual(3);expect(raster["height"]).toEqual(1);expect(raster["indices"]).toEqual([0,1,255]);expect(raster["rgba"]).toEqual([255,0,7,255,2,255,0,4,0,0,0,0]);
 const data=Buffer.from(raster.indices.flatMap(index=>{const color=raster.palette[index];return color?[color.r,color.g,color.b,color.a].map(v=>Math.min(v,255)):[0,0,0,0];}));
 expect([...data]).toEqual(raster.rgba);
 const encoded=PNG.sync.write({width:raster.width,height:raster.height,data} as PNG),decoded=PNG.sync.read(encoded);
 expect([decoded.width,decoded.height]).toEqual([raster.width,raster.height]);expect([...decoded.data]).toEqual(raster.rgba);
 
});

test("wfc2d solver text matches the native format through SQLite", async () => {
  for (const text of fixture.solverText.canonical) {
    const solver = wfc2dSolverFromText(text);
    expect(wfc2dSolverToText(solver)).toBe(text);
    const projection = await wfc2dSnapshotToSqliteDatabase({ ...state(), solver });
    const db = Database.deserialize(await exportSqliteDatabase(projection));
    try {
      expect(db.query("SELECT solver FROM wfc2d_document").get()).toEqual({ solver: text });
      const decoded = await wfc2dSnapshotFromSqliteDatabase(await importSqliteDatabase(db.serialize()));
      expect(decoded.solver).toEqual(solver);
    } finally {
      db.close();
    }
  }
  for (const text of fixture.solverText.rejected) {
    expect(() => wfc2dSolverFromText(text)).toThrow(TypeError);
  }
});
test("wfc2d restricted tile ids count against the row limit",async()=>{
 const{restrictedTiles,rows}=fixture.restrictionRowLimit,ids=Array.from({length:restrictedTiles},(_,index)=>"t"+index);
 const source={...state(),tiles:[],edges:[],rules:[],slots:[{id:"s",x:bits("0000000000000000"),y:bits("0000000000000000"),width:bits("3ff0000000000000"),height:bits("3ff0000000000000"),allowedTileIds:ids}]};
 const database=await wfc2dSnapshotToSqliteDatabase(source,{maxRows:rows}),independent=Database.deserialize(await exportSqliteDatabase(database));
 try{const names=independent.query("SELECT name FROM sqlite_schema WHERE type='table'").all()as{name:string}[];expect(names.reduce((sum,{name})=>sum+(independent.query("SELECT COUNT(*) AS n FROM "+name).get()as{n:number}).n,0)).toBe(rows);}finally{independent.close();}
 expect(await wfc2dSnapshotFromSqliteDatabase(database,{maxRows:rows})).toEqual(source);
 await expect(wfc2dSnapshotToSqliteDatabase(source,{maxRows:rows-1})).rejects.toThrow();await expect(wfc2dSnapshotFromSqliteDatabase(database,{maxRows:rows-1})).rejects.toThrow();
});
