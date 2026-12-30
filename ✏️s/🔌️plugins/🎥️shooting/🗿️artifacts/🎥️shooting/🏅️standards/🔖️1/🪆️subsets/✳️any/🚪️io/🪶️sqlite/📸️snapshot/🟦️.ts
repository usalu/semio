/// <reference path="./🗄️.d.ts" />
import sql from "./🗄️.sql" with {type:"text"};
import type {ShootingSnapshot,ShootingAsset,ShootingCamera,ShootingSceneLighting,ShootingSun,ShootingAmbient,ShootingShadow,ShootingMaterial,ShootingDrawing,ShootingLayerMapping,ShootingSection} from "../../../🧬️schema/📸️snapshot/🟦️.ts";
import {encodeIeee754Cells,readBinary64,ieee754IsNull,type Ieee754Column} from "@semio-tech/framework/io/sqlite-snapshot/ieee754";
import {parseShootingDrawing,parseShootingSection,parseShootingShotSources,validateShootingSourceReferences} from "../../../🧬️schema/🟦️.ts";
import {binary64,binary64Value,parseBinary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {ArtifactSqliteProjection,artifactSqliteCheckpoint,artifactSqliteTables,artifactSqliteInteger,artifactSqliteText,artifactSqliteDocument,artifactSqliteOrderedRowsControlled,type ArtifactSqliteOptions} from "@semio-tech/framework/io/sqlite-snapshot/artifact";
import type {SqliteDatabase,SqliteRow} from "@semio-tech/framework/io/sqlite-snapshot";
/** 📐️ Exact owned three-component binary64 geometry. */
export type ShootingSqliteVector3=[Binary64,Binary64,Binary64];
/** 🧭️ Exact owned quaternion component identities. */
export type ShootingSqliteVector4=[Binary64,Binary64,Binary64,Binary64];
/** 🧱️ Asset geometry without JavaScript NaN conversion. */
export type ShootingSqliteAsset=Omit<ShootingAsset,"origin"|"orientation"|"scale">&{origin:ShootingSqliteVector3;orientation?:ShootingSqliteVector4;scale?:ShootingSqliteVector3};
/** 📷️ Camera geometry including genuine optional up direction. */
export type ShootingSqliteCamera=Omit<ShootingCamera,"position"|"target"|"zoom"|"fov"|"up">&{position:ShootingSqliteVector3;target:ShootingSqliteVector3;zoom:Binary64;fov:Binary64;up?:ShootingSqliteVector3};
/** 🌞️ Persisted scene lighting with all nine exact numeric identities. */
export type ShootingSqliteScene=Omit<ShootingSceneLighting,"sun"|"ambient"|"shadow"|"material">&{sun:Omit<ShootingSun,"azimuth"|"elevation"|"intensity">&{azimuth:Binary64;elevation:Binary64;intensity:Binary64};ambient:Omit<ShootingAmbient,"intensity">&{intensity:Binary64};shadow:Omit<ShootingShadow,"opacity"|"softness">&{opacity:Binary64;softness:Binary64};material:Omit<ShootingMaterial,"metalness"|"roughness"|"emissiveIntensity">&{metalness:Binary64;roughness:Binary64;emissiveIntensity:Binary64}};
/** 🎥️ Complete persisted Shooting fields at the exact relational boundary. */
export type ShootingSqliteSnapshot=Omit<ShootingSnapshot,"assets"|"savedCameras"|"scene">&{assets:ShootingSqliteAsset[];savedCameras:{id:string;label:string;camera:ShootingSqliteCamera}[];scene:ShootingSqliteScene};
export const SHOOTING_SQLITE_SCHEMA:string=sql;
const SCENE:readonly Ieee754Column[]=[{index:4,width:64},{index:5,width:64},{index:6,width:64},{index:8,width:64},{index:11,width:64},{index:12,width:64},{index:14,width:64},{index:15,width:64},{index:17,width:64}];
const ASSET:readonly Ieee754Column[]=[{index:7,width:64},{index:8,width:64},{index:9,width:64},{index:10,width:64},{index:11,width:64},{index:12,width:64},{index:13,width:64},{index:14,width:64},{index:15,width:64},{index:16,width:64}];
const CAMERA:readonly Ieee754Column[]=[{index:5,width:64},{index:6,width:64},{index:7,width:64},{index:8,width:64},{index:9,width:64},{index:10,width:64},{index:11,width:64},{index:12,width:64},{index:13,width:64},{index:14,width:64},{index:15,width:64}];
const SHOT:readonly Ieee754Column[]=[{index:14,width:64},{index:21,width:64},{index:22,width:64},{index:23,width:64},{index:24,width:64},{index:25,width:64},{index:29,width:64},{index:31,width:64},{index:32,width:64}];
const SECTION:readonly Ieee754Column[]=[{index:3,width:64},{index:4,width:64},{index:5,width:64},{index:6,width:64},{index:7,width:64},{index:8,width:64}];
const SOURCE:readonly Ieee754Column[]=[{index:5,width:64}];
const MAPPING:readonly Ieee754Column[]=[{index:7,width:64},{index:10,width:64}];
function drawingCells(value: unknown): (string | bigint | Binary64 | null)[] {
  if (value === undefined) return Array(19).fill(null);
  const d = parseShootingDrawing(value);
  return [
    boolean(d.background), boolean(d.fill), optionalText(d.fillColor), binary64(d.fillOpacity),
    boolean(d.visibleLines), boolean(d.hiddenLines), boolean(d.outlineLines), d.visibleColor, d.hiddenColor, d.outlineColor,
    binary64(d.visibleWidth), binary64(d.hiddenWidth), binary64(d.outlineWidth), binary64(d.lineEasing), binary64(d.creaseAngle),
    boolean(d.intersectionLines), d.fillStyle, BigInt(d.fillTones), d.sectionWidth === undefined ? null : binary64(d.sectionWidth),
  ];
}
function mappingCells(shot: bigint, ordinal: number, mapping: ShootingLayerMapping) {
  return [1n, 1n, shot, BigInt(ordinal), mapping.source, mapping.target ?? null, mapping.color ?? null, mapping.width === undefined ? null : binary64(mapping.width), mapping.fillColor ?? null, boolean(mapping.visible), mapping.opacity === undefined ? null : binary64(mapping.opacity)];
}
/** 🗂️ Restores one shot's mappings from its rows, which carry dense ordinals. */
function restoreLayerMappings(rows: readonly SqliteRow[]): unknown[] {
  const ordered = new Array<unknown>(rows.length);
  for (const row of rows) {
    const ordinal = readPage(row, 3);
    if (ordinal >= rows.length || ordered[ordinal] !== undefined) throw Error("Shooting layer mappings require dense unique ordinals");
    ordered[ordinal] = {
      source: artifactSqliteText(row, 4),
      ...(row.values[5] === null ? {} : { target: artifactSqliteText(row, 5) }),
      ...(row.values[6] === null ? {} : { color: artifactSqliteText(row, 6) }),
      ...(ieee754IsNull(row, 7, MAPPING) ? {} : { width: binary64Value(readBinary64(row, 7, MAPPING)) }),
      ...(row.values[8] === null ? {} : { fillColor: artifactSqliteText(row, 8) }),
      visible: readBoolean(row, 9),
      ...(ieee754IsNull(row, 10, MAPPING) ? {} : { opacity: binary64Value(readBinary64(row, 10, MAPPING)) }),
    };
  }
  return ordered;
}
function restoreDrawing(row: SqliteRow, mappings: readonly SqliteRow[]): ShootingDrawing | undefined {
  if (row.values.slice(11, 30).every(value => value === null) && row.values.slice(33, 47).every(value => value === null)) {
    if (mappings.length > 0) throw Error("Shooting layer mappings require drawing settings");
    return undefined;
  }
  const number = (index: number) => binary64Value(readBinary64(row, index, SHOT));
  return parseShootingDrawing({
    background: readBoolean(row, 11),
    fill: readBoolean(row, 12),
    ...(row.values[13] === null ? {} : { fillColor: artifactSqliteText(row, 13) }),
    fillOpacity: number(14),
    visibleLines: readBoolean(row, 15),
    hiddenLines: readBoolean(row, 16),
    outlineLines: readBoolean(row, 17),
    visibleColor: artifactSqliteText(row, 18),
    hiddenColor: artifactSqliteText(row, 19),
    outlineColor: artifactSqliteText(row, 20),
    visibleWidth: number(21),
    hiddenWidth: number(22),
    outlineWidth: number(23),
    ...(ieee754IsNull(row, 29, SHOT) ? {} : { sectionWidth: number(29) }),
    lineEasing: number(24),
    creaseAngle: number(25),
    intersectionLines: readBoolean(row, 26),
    fillStyle: artifactSqliteText(row, 27),
    fillTones: readPage(row, 28),
    layerMappings: restoreLayerMappings(mappings),
  });
}
function sectionCells(shot: bigint, value: unknown) {
  const section = parseShootingSection(value);
  return [1n, 1n, shot, ...section.origin.map(component => binary64(component)), ...section.normal.map(component => binary64(component)), section.hatch, section.fill ?? null];
}
/** ✂️ Restores the cut plane one shot owns, when it has one. */
function restoreSection(row: SqliteRow): ShootingSection {
  const component = (index: number) => binary64Value(readBinary64(row, index, SECTION));
  return parseShootingSection({ origin: [component(3), component(4), component(5)], normal: [component(6), component(7), component(8)], hatch: artifactSqliteText(row, 9), ...(row.values[10] === null ? {} : { fill: artifactSqliteText(row, 10) }) });
}
function sheet(value: unknown, maximum: number): Binary64 | null {
  if (value === undefined) return null;
  if (typeof value !== "number" || !(value > 0) || value > maximum) throw Error("Shooting requires a valid resolution and drawing scale");
  return binary64(value);
}
/** 📏️ Restores one optional sheet number within its persisted domain. */
function readSheet(row: SqliteRow, column: number, minimum: number, maximum: number): number | undefined {
  if (ieee754IsNull(row, column, SHOT)) return undefined;
  const value = binary64Value(readBinary64(row, column, SHOT));
  if (!(value >= minimum) || value > maximum) throw Error("Shooting requires a valid resolution and drawing scale");
  return value;
}
function resolution(value: unknown): Binary64 | null {
  if (typeof value === "number" && value < 1) throw Error("Shooting requires a valid resolution and drawing scale");
  return sheet(value, 2400);
}
function record(value:unknown,required:readonly string[],optional:readonly string[]=[]):Record<string,unknown>{if(value===null||typeof value!=="object"||Array.isArray(value)||Object.keys(value).some(key=>!required.includes(key)&&!optional.includes(key))||required.some(key=>!Object.hasOwn(value,key)))throw Error("Shooting requires exact complete native fields");return value as Record<string,unknown>}
function text(value:unknown):string{if(typeof value!=="string")throw Error("Shooting requires native TEXT");return value}
function optionalText(value:unknown):string|null{return value===undefined?null:text(value)}
function word(value:unknown):Binary64{record(value,["bits"]);return parseBinary64(value)}
function vector(value:unknown,length:number):Binary64[]{if(!Array.isArray(value)||value.length!==length)throw Error("Shooting requires its native fixed geometry dimension");return value.map(word)}
function v3(value:unknown):ShootingSqliteVector3{const v=vector(value,3);return[v[0]!,v[1]!,v[2]!]}
function optionalVector(value:unknown,length:number):(Binary64|null)[]{return value===undefined?Array.from({length},()=>null):vector(value,length)}
function boolean(value:unknown):bigint{if(typeof value!=="boolean")throw Error("Shooting requires native booleans");return value?1n:0n}
function page(value:unknown):bigint{if(typeof value!=="number"||!Number.isSafeInteger(value)||value<0||value>4294967295)throw Error("Shooting dimension exceeds u32 width");return BigInt(value)}
function child(value:unknown):NonNullable<ShootingSnapshot["emblem"]>{const c=record(value,["childId","target"]),t=record(c.target,["artifactId","dialect"]),d=record(t.dialect,["artifactKind","standard","subset"]);return{childId:text(c.childId),target:{artifactId:text(t.artifactId),dialect:{artifactKind:text(d.artifactKind),standard:text(d.standard),subset:text(d.subset)}}}}
function identity(row:SqliteRow,columns:number):void{if(row.values.length!==columns||row.rowid<=0n||artifactSqliteInteger(row,0)!==row.rowid||artifactSqliteInteger(row,1)!==1n)throw Error("Shooting requires complete positive entities attached to its document")}
function read3(row:SqliteRow,start:number,columns:readonly Ieee754Column[]):ShootingSqliteVector3{return[readBinary64(row,start,columns),readBinary64(row,start+1,columns),readBinary64(row,start+2,columns)]}
function readOptional(row:SqliteRow,start:number,length:number,columns:readonly Ieee754Column[]):Binary64[]|undefined{const absent=ieee754IsNull(row,start,columns),values:Binary64[]=[];for(let i=0;i<length;i++){if(ieee754IsNull(row,start+i,columns)!==absent)throw Error("Shooting optional fixed geometry requires complete presence");if(!absent)values.push(readBinary64(row,start+i,columns))}return absent?undefined:values}
function readOptional3(row:SqliteRow,start:number,columns:readonly Ieee754Column[]):ShootingSqliteVector3|undefined{const v=readOptional(row,start,3,columns);return v?[v[0]!,v[1]!,v[2]!]:undefined}
function readOptional4(row:SqliteRow,start:number,columns:readonly Ieee754Column[]):ShootingSqliteVector4|undefined{const v=readOptional(row,start,4,columns);return v?[v[0]!,v[1]!,v[2]!,v[3]!]:undefined}
function readBoolean(row:SqliteRow,column:number):boolean{const value=artifactSqliteInteger(row,column);if(value!==0n&&value!==1n)throw Error("Shooting requires exact boolean width");return value===1n}
function readPage(row:SqliteRow,column:number):number{const value=artifactSqliteInteger(row,column);if(value<0n||value>4294967295n)throw Error("Shooting dimension exceeds u32 width");return Number(value)}
async function insertGeometry(out:ArtifactSqliteProjection,table:string,cells:Parameters<typeof encodeIeee754Cells>[0],columns:readonly Ieee754Column[],options:ArtifactSqliteOptions,id?:bigint):Promise<void>{await out.insert(table,encodeIeee754Cells(cells,columns,options.maxColumns).slice(1),id)}
/** 📤️ Projects individually declared persisted scene fields, ordered collections and optional emblem. */
export async function shootingSnapshotToSqliteDatabase(snapshot:ShootingSqliteSnapshot,options:ArtifactSqliteOptions={}):Promise<SqliteDatabase>{
 const out=await ArtifactSqliteProjection.create(sql,options),root=record(snapshot,["schema","assets","savedCameras","scene","shots","activeShotId","activeAssetId"],["emblem"]);
 if(!Array.isArray(root.assets)||!Array.isArray(root.savedCameras)||!Array.isArray(root.shots))throw Error("Shooting requires ordered native collections");const drawings=root.shots.map(shot=>{const drawing=(shot as {drawing?:unknown}|null)?.drawing;return drawing===undefined?undefined:parseShootingDrawing(drawing)});const selections=root.shots.map(shot=>{const sources=(shot as {sources?:unknown}|null)?.sources;return sources===undefined?undefined:parseShootingShotSources(sources)});validateShootingSourceReferences(root.assets.map(asset=>({id:text(record(asset,["id","name","url","format","origin"],["orientation","scale"]).id)})),selections.map(sources=>({sources})));out.checkRowsAdditional(selections.reduce((count,sources)=>count+(sources===undefined?0:1+sources.length),0)+2+root.assets.length+root.savedCameras.length+root.shots.length+(root.emblem===undefined?0:1)+drawings.reduce((count,drawing)=>count+(drawing?.layerMappings.length??0),0)+root.shots.filter(shot=>(shot as {section?:unknown}|null)?.section!==undefined).length);
 await out.insert("shooting_document",[text(root.schema),text(root.activeShotId),text(root.activeAssetId)],1n);
 const scene=record(root.scene,["background","sun","ambient","shadow","material"]),sun=record(scene.sun,["enabled","azimuth","elevation","intensity","color"]),ambient=record(scene.ambient,["intensity","color"]),shadow=record(scene.shadow,["enabled","opacity","softness"]),material=record(scene.material,["color","metalness","roughness","emissive","emissiveIntensity","stroke"]);
 await insertGeometry(out,"shooting_scene",[1n,1n,text(scene.background),boolean(sun.enabled),word(sun.azimuth),word(sun.elevation),word(sun.intensity),text(sun.color),word(ambient.intensity),text(ambient.color),boolean(shadow.enabled),word(shadow.opacity),word(shadow.softness),text(material.color),word(material.metalness),word(material.roughness),text(material.emissive),word(material.emissiveIntensity),text(material.stroke)],SCENE,options,1n);
 for(let ordinal=0;ordinal<root.assets.length;ordinal++){const a=record(root.assets[ordinal],["id","name","url","format","origin"],["orientation","scale"]);await insertGeometry(out,"shooting_asset",[1n,1n,BigInt(ordinal),text(a.id),text(a.name),text(a.url),text(a.format),...v3(a.origin),...optionalVector(a.orientation,4),...optionalVector(a.scale,3)],ASSET,options)}
 for(let ordinal=0;ordinal<root.savedCameras.length;ordinal++){const e=record(root.savedCameras[ordinal],["id","label","camera"]),c=record(e.camera,["position","target","zoom","fov"],["up","projection"]);await insertGeometry(out,"shooting_saved_camera",[1n,1n,BigInt(ordinal),text(e.id),text(e.label),...v3(c.position),...v3(c.target),word(c.zoom),word(c.fov),...optionalVector(c.up,3),optionalText(c.projection)],CAMERA,options)}
 for(let ordinal=0;ordinal<root.shots.length;ordinal++){const shot=record(root.shots[ordinal],["id","label","width","height","format","shape"],["background","cameraId","drawing","autoFit","resolution","scale","section","sources"]);await insertGeometry(out,"shooting_shot",[1n,1n,BigInt(ordinal),text(shot.id),text(shot.label),page(shot.width),page(shot.height),text(shot.format),text(shot.shape),optionalText(shot.background),optionalText(shot.cameraId),...drawingCells(shot.drawing),shot.autoFit===undefined?null:boolean(shot.autoFit),resolution(shot.resolution),sheet(shot.scale,1000000)],SHOT,options,BigInt(ordinal+1));if(shot.section!==undefined)await insertGeometry(out,"shooting_section",sectionCells(BigInt(ordinal+1),shot.section),SECTION,options)}
 for(let shot=0;shot<drawings.length;shot++){const mappings=drawings[shot]?.layerMappings??[];for(let ordinal=0;ordinal<mappings.length;ordinal++)await insertGeometry(out,"shooting_layer_mapping",mappingCells(BigInt(shot+1),ordinal,mappings[ordinal]!),MAPPING,options)}
 for(let shot=0;shot<selections.length;shot++){const sources=selections[shot];if(sources===undefined)continue;const owner=BigInt(shot+1);await out.insert("shooting_shot_sources",[1n,owner],owner);for(let ordinal=0;ordinal<sources.length;ordinal++){const source=sources[ordinal]!;await insertGeometry(out,"shooting_shot_source",[1n,1n,owner,BigInt(ordinal),source.assetId,source.opacity===undefined?null:binary64(source.opacity),source.role??null],SOURCE,options)}}
 if(root.emblem!==undefined){const c=child(root.emblem),t=c.target;await out.insert("shooting_emblem",[1n,c.childId,t.artifactId,t.dialect.artifactKind,t.dialect.standard,t.dialect.subset])}return out.finish();
}
/** 📥️ Restores only the exact persisted authority after typed shape, ownership and ordinal validation. */
export async function shootingSnapshotFromSqliteDatabase(database:SqliteDatabase,options:ArtifactSqliteOptions={}):Promise<ShootingSqliteSnapshot>{
 const tables=await artifactSqliteTables(database,sql,options),document=artifactSqliteDocument(tables[0]!);if(document.values.length!==4||tables[1]!.length!==1||tables[1]![0]!.rowid!==1n||tables[5]!.length>1)throw Error("Shooting requires one document, one scene and at most one emblem");const r=tables[1]![0]!;identity(r,37);
 const scene:ShootingSqliteScene={background:artifactSqliteText(r,2),sun:{enabled:readBoolean(r,3),azimuth:readBinary64(r,4,SCENE),elevation:readBinary64(r,5,SCENE),intensity:readBinary64(r,6,SCENE),color:artifactSqliteText(r,7)},ambient:{intensity:readBinary64(r,8,SCENE),color:artifactSqliteText(r,9)},shadow:{enabled:readBoolean(r,10),opacity:readBinary64(r,11,SCENE),softness:readBinary64(r,12,SCENE)},material:{color:artifactSqliteText(r,13),metalness:readBinary64(r,14,SCENE),roughness:readBinary64(r,15,SCENE),emissive:artifactSqliteText(r,16),emissiveIntensity:readBinary64(r,17,SCENE),stroke:artifactSqliteText(r,18)}};
 const assets:ShootingSqliteAsset[]=[],savedCameras:ShootingSqliteSnapshot["savedCameras"]=[],shots:ShootingSnapshot["shots"]=[];
 const groups=[await artifactSqliteOrderedRowsControlled(tables[2]!,2,options),await artifactSqliteOrderedRowsControlled(tables[3]!,2,options),await artifactSqliteOrderedRowsControlled(tables[4]!,2,options)];const total=groups.reduce((sum,rows)=>sum+rows.length,0)+2+tables[5]!.length+tables[6]!.length+tables[7]!.length+tables[8]!.length+tables[9]!.length;let completed=2;
 const mappingRows=new Map<bigint,SqliteRow[]>(),mappingIds=new Set<bigint>();for(const row of tables[6]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,15);if(mappingIds.has(row.rowid))throw Error("Shooting layer mappings require unique entities");mappingIds.add(row.rowid);const shot=artifactSqliteInteger(row,2),rows=mappingRows.get(shot);if(rows===undefined)mappingRows.set(shot,[row]);else rows.push(row);completed++}
 const sectionRows=new Map<bigint,SqliteRow>(),sectionIds=new Set<bigint>();for(const row of tables[7]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,23);const shot=artifactSqliteInteger(row,2);if(sectionIds.has(row.rowid)||sectionRows.has(shot))throw Error("Shooting requires at most one valid section per shot");sectionIds.add(row.rowid);sectionRows.set(shot,row);completed++}
 const sourceRows=new Map<bigint,SqliteRow[]>(),sourceIds=new Set<bigint>();for(const row of tables[9]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,9);if(sourceIds.has(row.rowid))throw Error("Shooting sources require unique entities");sourceIds.add(row.rowid);const owner=artifactSqliteInteger(row,2),rows=sourceRows.get(owner);if(rows===undefined)sourceRows.set(owner,[row]);else rows.push(row);completed++}
 const selections=new Map<bigint,unknown[]>(),selectionIds=new Set<bigint>();for(const row of tables[8]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,3);const shot=artifactSqliteInteger(row,2);if(selectionIds.has(row.rowid)||selections.has(shot))throw Error("Shooting requires at most one source selection per shot");selectionIds.add(row.rowid);const rows=sourceRows.get(row.rowid)??[],ordered=new Array<unknown>(rows.length);sourceRows.delete(row.rowid);for(const source of rows){const ordinal=readPage(source,3);if(ordinal>=rows.length||ordered[ordinal]!==undefined)throw Error("Shooting sources require dense ordinals");ordered[ordinal]={assetId:artifactSqliteText(source,4),...(ieee754IsNull(source,5,SOURCE)?{}:{opacity:binary64Value(readBinary64(source,5,SOURCE))}),...(source.values[6]===null?{}:{role:artifactSqliteText(source,6)})}}selections.set(shot,parseShootingShotSources(ordered));completed++}
 if(sourceRows.size>0)throw Error("Shooting sources require an owning selection");
 for(const row of groups[0]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,37);const a:ShootingSqliteAsset={id:artifactSqliteText(row,3),name:artifactSqliteText(row,4),url:artifactSqliteText(row,5),format:artifactSqliteText(row,6),origin:read3(row,7,ASSET)},orientation=readOptional4(row,10,ASSET),scale=readOptional3(row,14,ASSET);if(orientation!==undefined)a.orientation=orientation;if(scale!==undefined)a.scale=scale;assets.push(a);completed++}
 for(const row of groups[1]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,39);const c:ShootingSqliteCamera={position:read3(row,5,CAMERA),target:read3(row,8,CAMERA),zoom:readBinary64(row,11,CAMERA),fov:readBinary64(row,12,CAMERA)},up=readOptional3(row,13,CAMERA);if(up!==undefined)c.up=up;if(row.values[16]!==null)c.projection=artifactSqliteText(row,16);savedCameras.push({id:artifactSqliteText(row,3),label:artifactSqliteText(row,4),camera:c});completed++}
 for(const row of groups[2]!){if(completed%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total);identity(row,51);const shot:ShootingSnapshot["shots"][number]={id:artifactSqliteText(row,3),label:artifactSqliteText(row,4),width:readPage(row,5),height:readPage(row,6),format:artifactSqliteText(row,7),shape:artifactSqliteText(row,8)};if(row.values[9]!==null)shot.background=artifactSqliteText(row,9);if(row.values[10]!==null)shot.cameraId=artifactSqliteText(row,10);const drawing=restoreDrawing(row,mappingRows.get(row.rowid)??[]);mappingRows.delete(row.rowid);if(drawing!==undefined)shot.drawing=drawing;if(row.values[30]!==null)shot.autoFit=readBoolean(row,30);const resolved=readSheet(row,31,1,2400),scaled=readSheet(row,32,Number.MIN_VALUE,1000000);if(resolved!==undefined)shot.resolution=resolved;if(scaled!==undefined)shot.scale=scaled;const sources=selections.get(row.rowid);selections.delete(row.rowid);if(sources!==undefined)shot.sources=sources as NonNullable<ShootingSnapshot["shots"][number]["sources"]>;const section=sectionRows.get(row.rowid);sectionRows.delete(row.rowid);if(section!==undefined)shot.section=restoreSection(section);shots.push(shot);completed++}
 if(mappingRows.size>0)throw Error("Shooting layer mappings require an owning shot");
 if(sectionRows.size>0)throw Error("Shooting sections require an owning shot");
 if(selections.size>0)throw Error("Shooting source selections require an owning shot");
 validateShootingSourceReferences(assets,shots);
 const result:ShootingSqliteSnapshot={schema:artifactSqliteText(document,1),assets,savedCameras,scene,shots,activeShotId:artifactSqliteText(document,2),activeAssetId:artifactSqliteText(document,3)};const emblem=tables[5]![0];if(emblem!==undefined){identity(emblem,7);result.emblem={childId:artifactSqliteText(emblem,2),target:{artifactId:artifactSqliteText(emblem,3),dialect:{artifactKind:artifactSqliteText(emblem,4),standard:artifactSqliteText(emblem,5),subset:artifactSqliteText(emblem,6)}}};completed++}await artifactSqliteCheckpoint(options,"reconstructSnapshot",completed,total,false);return result;
}

