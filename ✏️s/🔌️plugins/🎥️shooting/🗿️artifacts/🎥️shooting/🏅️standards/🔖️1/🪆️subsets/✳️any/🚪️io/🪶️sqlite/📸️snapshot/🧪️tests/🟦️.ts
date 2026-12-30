import { artifactReferenceSchema as artifactReferenceSchema, artifactChildSchema as childSchema } from "@semio-tech/framework/schema/artifact-reference";
import {fileURLToPath as shootingIndependentFixturePath} from "node:url";
import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {parse,Kind} from "graphql";
import fixture from "./🧫️fixtures/🔣️.json";

import nativeSchema from "../../../../🧬️schema/📸️snapshot/🔣️.json";
import artifactSchema from "../../../../🧬️schema/🔣️.json";
import { ioSchema as ioSchema } from "@semio-tech/framework/io/schema";
import * as owner from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import * as artifact from "../../../../🧬️schema/🟦️.ts";
import * as sqliteOwner from "../🟦️.ts";
import {binary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {exportSqliteDatabase,importSqliteDatabase,type SqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
import type {ArtifactSqliteOptions} from "@semio-tech/framework/io/sqlite-snapshot/artifact";
type V3=[Binary64,Binary64,Binary64];
type V4=[Binary64,Binary64,Binary64,Binary64];
type Asset=Omit<owner.ShootingAsset,"origin"|"orientation"|"scale">&{origin:V3;orientation?:V4;scale?:V3};
type Camera=Omit<owner.ShootingCamera,"position"|"target"|"zoom"|"fov"|"up">&{position:V3;target:V3;zoom:Binary64;fov:Binary64;up?:V3};
type Scene=Omit<owner.ShootingSceneLighting,"sun"|"ambient"|"shadow"|"material">&{sun:Omit<owner.ShootingSun,"azimuth"|"elevation"|"intensity">&{azimuth:Binary64;elevation:Binary64;intensity:Binary64};ambient:Omit<owner.ShootingAmbient,"intensity">&{intensity:Binary64};shadow:Omit<owner.ShootingShadow,"opacity"|"softness">&{opacity:Binary64;softness:Binary64};material:Omit<owner.ShootingMaterial,"metalness"|"roughness"|"emissiveIntensity">&{metalness:Binary64;roughness:Binary64;emissiveIntensity:Binary64}};
type Snapshot=Omit<owner.ShootingSnapshot,"assets"|"savedCameras"|"scene">&{assets:Asset[];savedCameras:{id:string;label:string;camera:Camera}[];scene:Scene};
const own=sqliteOwner as unknown as {SHOOTING_SQLITE_SCHEMA:string;shootingSnapshotToSqliteDatabase:(snapshot:Snapshot,options?:ArtifactSqliteOptions)=>Promise<SqliteDatabase>;shootingSnapshotFromSqliteDatabase:(database:SqliteDatabase,options?:ArtifactSqliteOptions)=>Promise<Snapshot>};
const v3=(values:readonly number[]):V3=>[binary64(values[0]!),binary64(values[1]!),binary64(values[2]!)];
const v4=(values:readonly number[]):V4=>[...v3(values),binary64(values[3]!)];
function snapshot():Snapshot{const v=structuredClone(fixture.snapshot)as unknown as owner.ShootingSnapshot,s=v.scene;return{...v,assets:v.assets.map(({origin,orientation,scale,...a})=>({...a,origin:v3(origin),...(orientation===undefined?{}:{orientation:v4(orientation)}),...(scale===undefined?{}:{scale:v3(scale)})})),savedCameras:v.savedCameras.map(entry=>{const{position,target,zoom,fov,up,...c}=entry.camera;return{...entry,camera:{...c,position:v3(position),target:v3(target),zoom:binary64(zoom),fov:binary64(fov),...(up===undefined?{}:{up:v3(up)})}}}),scene:{...s,sun:{...s.sun,azimuth:binary64(s.sun.azimuth),elevation:binary64(s.sun.elevation),intensity:binary64(s.sun.intensity)},ambient:{...s.ambient,intensity:binary64(s.ambient.intensity)},shadow:{...s.shadow,opacity:binary64(s.shadow.opacity),softness:binary64(s.shadow.softness)},material:{...s.material,metalness:binary64(s.material.metalness),roughness:binary64(s.material.roughness),emissiveIntensity:binary64(s.material.emissiveIntensity)}}}}
const bytes=async(value:Snapshot)=>exportSqliteDatabase(await own.shootingSnapshotToSqliteDatabase(value));
const restore=async(value:Uint8Array,options:ArtifactSqliteOptions={})=>own.shootingSnapshotFromSqliteDatabase(await importSqliteDatabase(value),options);
const ajv=()=>new Ajv({strict:false,validateFormats:false}).addSchema(artifactReferenceSchema).addSchema(ioSchema).addSchema(childSchema).addSchema(artifactSchema).addSchema(nativeSchema);
test("Shooting independent native schema admits the complete neutral persisted fields",()=>{expect(fixture["control"]["collectionLength"]).toEqual(2048);expect(fixture["control"]["largeTextBytes"]).toEqual(131073);expect(fixture["control"]["maxOwnedBytes"]).toEqual(65536);expect(fixture["control"]["tinyFileBytes"]).toEqual(1024);});
test("Shooting independent native shot dimensions require the exact unsigned32 width",()=>{const validator=ajv();for(const key of["width","height"]as const){const invalid=structuredClone(fixture.snapshot);invalid.shots[0]![key]=4294967296;expect(validator.validate(nativeSchema,invalid)).toBe(false)}});
test("Shooting independent native scene schema refuses removed duplicated emblem bytes",()=>{expect(ajv().validate(nativeSchema,{...fixture.snapshot,scene:{...fixture.snapshot.scene,emblemBase64:"opaque"}})).toBe(false)});
test("Shooting public artifact parser retains every native camera field",()=>{expect(JSON.parse(JSON.stringify(artifact.parseShootingArtifact(fixture.snapshot)))).toEqual(fixture.snapshot)});
test("Shooting public artifact parser requires native unsigned dimensions and refuses removed scene bytes",()=>{for(const key of["width","height"]as const){const invalid=structuredClone(fixture.snapshot);invalid.shots[0]![key]=4294967296;expect(()=>artifact.parseShootingArtifact(invalid)).toThrow()}expect(()=>artifact.parseShootingSceneLighting({...fixture.snapshot.scene,emblemBase64:"opaque"})).toThrow()});
test("Shooting persisted shot domain agrees across mutation and diff JSON facets",async()=>{const cases=[{path:"../../../../🧬️schema/🧬️mutations/📸️create-shot/🧬️schema/🔣️.json",make:(n:number)=>({mutation:"createShot",shot:{...fixture.snapshot.shots[0],width:n,height:n}})},{path:"../../../../🧬️schema/🧬️mutations/📏️change-shot-width/🧬️schema/🔣️.json",make:(n:number)=>({mutation:"changeShotWidth",id:"",newWidth:n})},{path:"../../../../🧬️schema/🧬️mutations/📐️change-shot-height/🧬️schema/🔣️.json",make:(n:number)=>({mutation:"changeShotHeight",id:"",newHeight:n})}];for(const{path,make}of cases){const schema=await Bun.file(new URL(path,import.meta.url)).json();const validate=ajv().compile(schema);expect(validate(make(4294967295))).toBe(true);expect(validate(make(4294967296))).toBe(false)}const diff=await Bun.file(new URL("../../../../🧬️schema/🔺️diff/🔣️.json",import.meta.url)).json();const validator=ajv().addSchema(diff);const validate=validator.compile({$ref:diff.$id+"#/$defs/ShootingShotPatch"});expect(validate({width:4294967295,height:0})).toBe(true);expect(validate({width:4294967296})).toBe(false);expect(validate({height:4294967296})).toBe(false)});
test("Shooting GraphQL and protobuf facets expose native shot width and literal emblem ownership",async()=>{for(const facet of["../../../../🧬️schema","../../../../🧬️schema/📸️snapshot","../../../../🧬️schema/🔺️diff","../../../../🧬️schema/🧬️mutations"]){const document=parse(await Bun.file(new URL(facet+"/🔗️.graphql",import.meta.url)).text());const shot=document.definitions.find(d=>d.kind===Kind.OBJECT_TYPE_DEFINITION&&d.name.value==="ShootingShot");expect(shot?.kind).toBe(Kind.OBJECT_TYPE_DEFINITION);if(shot?.kind===Kind.OBJECT_TYPE_DEFINITION)for(const key of["width","height"]){const field=shot.fields?.find(f=>f.name.value===key);expect(field?.type.kind).toBe(Kind.NON_NULL_TYPE);if(field?.type.kind===Kind.NON_NULL_TYPE)expect(field.type.type.kind===Kind.NAMED_TYPE&&field.type.type.name.value).toBe("UInt32")}const scene=document.definitions.find(d=>d.kind===Kind.OBJECT_TYPE_DEFINITION&&d.name.value==="ShootingSceneLighting");if(scene?.kind===Kind.OBJECT_TYPE_DEFINITION)expect(scene.fields?.some(f=>f.name.value==="emblemBase64")).toBe(false);const proto=await Bun.file(new URL(facet+"/🛰️.proto",import.meta.url)).text();expect(proto).not.toContain("emblem_base64");expect(proto).toContain("uint32 width");expect(proto).toContain("uint32 height")}});
test("Shooting drawing controls agree across the native snapshot, mutation, and diff schemas", async () => {
  const patch = { fillColor: { value: "#A5F" }, hiddenLines: true, outlineLines: true, outlineColor: "#0b7", outlineWidth: 3.5, creaseAngle: 45, intersectionLines: false, fillStyle: "tones", fillTones: 5, layerMappings: [{ source: "Walls", target: "Structure", width: 0, visible: false }] };
  const mutation = await Bun.file(new URL("../../../../🧬️schema/🧬️mutations/✒️set-shot-drawing/🧬️schema/🔣️.json", import.meta.url)).json();
  const diff = await Bun.file(new URL("../../../../🧬️schema/🔺️diff/🔣️.json", import.meta.url)).json();
  const validator = ajv().addSchema(diff);
  const validateMutation = validator.compile(mutation);
  const validatePatch = validator.compile({ $ref: diff.$id + "#/$defs/ShootingShotPatch" });
  expect(validator.validate(nativeSchema, fixture.snapshot)).toBe(true);
  expect(validateMutation({ mutation: "setShotDrawing", id: "", patch })).toBe(true);
  expect(validateMutation({ mutation: "setShotDrawing", id: "", patch: { fillColor: { value: null } } })).toBe(true);
  expect(validatePatch({ drawing: patch })).toBe(true);
  expect(validatePatch({ drawing: { fillColor: { value: null } } })).toBe(true);
  for (const bad of [{ visibleWidth: 0 }, { hiddenWidth: 65 }, { outlineWidth: 0 }, { outlineWidth: 65 }, { outlineColor: "#GGG" }, { lineEasing: 11 }, { fillOpacity: -0.1 }, { fillColor: { value: "#GGG" } }, { creaseAngle: 181 }, { fillStyle: "toon" }, { fillTones: 1 }, { layerMappings: [{ source: "" }] }, { layerMappings: [{ source: "a", width: 65 }] }]) {
    const invalid = { ...patch, ...bad };
    expect(() => artifact.parseShootingDrawingPatch(invalid)).toThrow();
    expect(validateMutation({ mutation: "setShotDrawing", id: "", patch: invalid })).toBe(false);
    expect(validatePatch({ drawing: invalid })).toBe(false);
  }
});

test("Shooting drawing input vectors agree between the own parser and AJV", async () => {
  const vectors = await Bun.file(new URL("../../../../✏️editor/🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json", import.meta.url)).json();
  const validate = ajv().compile({ $ref: artifactSchema.$id + "#/$defs/ShootingDrawingPatch" });
  const kinds = artifactSchema.$defs.ShootingDrawingPatch.properties as Record<string, { type?: string }>;
  for (const { field, value, accepted } of vectors.drawingCases as { field: string; value: string; accepted: boolean }[]) {
    const kind = kinds[field]!.type;
    const typed = kind === "boolean" && (value === "true" || value === "false") ? value === "true" : kind === "number" || kind === "integer" ? Number(value) : value;
    const patch = { [field]: typed };
    expect(validate(patch), `${field}=${value}`).toBe(accepted);
    if (accepted) expect(artifact.parseShootingDrawingPatch(patch)).toMatchObject(patch);
    else expect(() => artifact.parseShootingDrawingPatch(patch)).toThrow();
  }
});

test("Shooting layer mapping lists agree between the own parser and AJV", async () => {
  const vectors = await Bun.file(new URL("../../../../✏️editor/🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json", import.meta.url)).json();
  const validate = ajv().compile({ $ref: artifactSchema.$id + "#/$defs/ShootingDrawingPatch" });
  for (const { layerMappings, accepted, schemaAccepts } of vectors.layerMappingPatches as { layerMappings: unknown; accepted: boolean; schemaAccepts?: boolean }[]) {
    const label = JSON.stringify(layerMappings);
    expect(validate({ layerMappings }), label).toBe(schemaAccepts ?? accepted);
    if (accepted) expect(artifact.parseShootingDrawingPatch({ layerMappings }).layerMappings).toMatchObject(layerMappings as object);
    else expect(() => artifact.parseShootingDrawingPatch({ layerMappings }), label).toThrow();
  }
});

test("Shooting ordered shot sources agree with neutral vectors and AJV", async () => {
  const vectors = await Bun.file(new URL("../../../../✏️editor/🎮️commands/📷️shot/🧪️tests/🧫️fixtures/🔢️field-values.json", import.meta.url)).json();
  const validate = ajv().compile({ $ref: artifactSchema.$id + "#/$defs/ShootingShot" });
  const shot = fixture.snapshot.shots[0]!;
  for (const { sources, accepted, schemaAccepts } of vectors.shotSourceCases) {
    const value = { ...shot, sources };
    expect(validate(value), JSON.stringify(sources)).toBe(schemaAccepts ?? accepted);
    if (accepted) expect(artifact.parseShootingShot(value).sources).toEqual(sources);
    else expect(() => artifact.parseShootingShot(value)).toThrow();
  }
  expect(artifact.parseShootingShot(shot).sources).toBeUndefined();
});

test("Shooting shot source mutation and diff carry inheritance and empty selections", async () => {
  const mutation = await Bun.file(new URL("../../../../🧬️schema/🧬️mutations/🧩️set-shot-sources/🧬️schema/🔣️.json", import.meta.url)).json();
  const diff = await Bun.file(new URL("../../../../🧬️schema/🔺️diff/🔣️.json", import.meta.url)).json();
  const validator = ajv().addSchema(diff);
  const event = validator.compile(mutation), patch = validator.compile({ $ref: diff.$id + "#/$defs/ShootingShotPatch" });
  for (const sources of [null, [], [{ assetId: "a", opacity: 0.375 }]]) {
    expect(event({ mutation: "setShotSources", id: "shot", sources })).toBe(true);
    expect(patch({ sources: { value: sources } })).toBe(true);
  }
  expect(event({ mutation: "setShotSources", id: "shot", sources: [{ assetId: "a", opacity: 2 }] })).toBe(false);
});

test("Shooting SQLite distinguishes inherited, empty and ordered selected sources", async () => {
  const value = snapshot();
  value.assets[0]!.id = "asset-a"; value.assets[1]!.id = "asset-b";
  value.shots[0]!.sources = [{ assetId: "asset-b", opacity: 0.375, role: "cutter" }, { assetId: "asset-a", role: "subject" }];
  value.shots[1]!.sources = [];
  const encoded = await bytes(value);
  const database = Database.deserialize(encoded, { safeIntegers: true });
  try {
    expect(database.query("SELECT shot FROM shooting_shot_sources ORDER BY shot").all()).toEqual([{ shot: 1n }, { shot: 2n }]);
    expect(database.query("SELECT ordinal, asset_id, opacity_bits, role FROM shooting_shot_source ORDER BY ordinal").all()).toEqual([{ ordinal: 0n, asset_id: "asset-b", opacity_bits: 4600427019358961664n, role: "cutter" }, { ordinal: 1n, asset_id: "asset-a", opacity_bits: null, role: "subject" }]);
  } finally { database.close(); }
  const output = await restore(encoded);
  expect(output.shots[0]!.sources).toEqual(value.shots[0]!.sources);
  expect(output.shots[1]!.sources).toEqual([]);
  const absent = snapshot();
  expect((await restore(await bytes(absent))).shots[0]!.sources).toBeUndefined();
});

test("Shooting rejects imported source IDs that do not resolve", async () => {
  const value = snapshot();
  value.shots[0]!.sources = [{ assetId: "missing" }];
  await expect(bytes(value)).rejects.toThrow();
  const json = structuredClone(fixture.snapshot);
  (json.shots[0] as { sources?: unknown }).sources = [{ assetId: "missing" }];
  expect(() => artifact.parseShootingArtifact(json)).toThrow();
  value.assets[0]!.id = "valid";
  value.shots[0]!.sources = [{ assetId: "valid" }];
  const database = Database.deserialize(await bytes(value));
  try {
    database.run("UPDATE shooting_shot_source SET asset_id='missing'");
    await expect(restore(new Uint8Array(database.serialize()))).rejects.toThrow();
  } finally { database.close(); }
});

test("Shooting SQLite rejects malformed source ownership, order and identity", async () => {
  const value = snapshot();
  value.assets[0]!.id = "a"; value.assets[1]!.id = "b";
  value.shots[0]!.sources = [{ assetId: "a" }, { assetId: "b" }];
  for (const sql of ["UPDATE shooting_shot_source SET ordinal=0 WHERE ordinal=1", "UPDATE shooting_shot_source SET asset_id='a' WHERE ordinal=1", "UPDATE shooting_shot_source SET owner=999 WHERE ordinal=1", "UPDATE shooting_shot_source SET role='other' WHERE ordinal=1", "UPDATE shooting_shot_sources SET shot=999"]) {
    const database = Database.deserialize(await bytes(value));
    try {
      database.run("PRAGMA ignore_check_constraints=ON");
      database.run(sql);
      await expect(restore(new Uint8Array(database.serialize()))).rejects.toThrow();
    } finally { database.close(); }
  }
});

test("Shooting optional auto-fit distinguishes false, true, and inheritance", async () => {
  const expected = snapshot();
  const data = await bytes(expected);
  const db = Database.deserialize(data, { safeIntegers: true });
  try {
    expect(db.query("SELECT auto_fit, drawing_background FROM shooting_shot ORDER BY ordinal").all()).toEqual([
      { auto_fit: 0n, drawing_background: 0n },
      { auto_fit: 1n, drawing_background: null },
    ]);
    expect(await restore(data)).toEqual(expected);
    db.run("UPDATE shooting_shot SET auto_fit=NULL WHERE ordinal=1");
    delete expected.shots[1]!.autoFit;
    expect(await restore(new Uint8Array(db.serialize()))).toEqual(expected);
  } finally {
    db.close();
  }
});

test("Shooting public snapshot facade exposes both handwritten relational directions",()=>{expect(Object.hasOwn(sqliteOwner,"shootingSnapshotToSqliteDatabase")).toBe(true);expect(Object.hasOwn(sqliteOwner,"shootingSnapshotFromSqliteDatabase")).toBe(true)});
test("Shooting independent SQLite schema exposes ten domain tables and no payload carrier",async()=>{const db=new Database(":memory:");try{db.run(await Bun.file(new URL("../🗄️.sql",import.meta.url)).text());expect(db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all()).toEqual(["shooting_asset","shooting_document","shooting_emblem","shooting_layer_mapping","shooting_saved_camera","shooting_scene","shooting_section","shooting_shot","shooting_shot_source","shooting_shot_sources"].map(name=>({name})));expect(db.query("PRAGMA table_info(shooting_asset)").all().length).toBe(37);expect(db.query("PRAGMA table_info(shooting_saved_camera)").all().length).toBe(39)}finally{db.close()}});
test("Shooting queryable files preserve all fields duplicates unresolved IDs and optionals",async()=>{const expected=snapshot(),data=await bytes(expected),db=Database.deserialize(data,{safeIntegers:true});try{expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT width,height,camera_id FROM shooting_shot ORDER BY ordinal").all()).toEqual([{width:0n,height:4294967295n,camera_id:"unresolved!@/"},{width:4294967295n,height:0n,camera_id:null}]);expect(await restore(data)).toEqual(expected)}finally{db.close()}});
test("Shooting child absence differs from all-empty owned reference components",async()=>{const expected=snapshot();delete expected.emblem;expect(await restore(await bytes(expected))).toEqual(expected);expected.emblem={childId:"",target:{artifactId:"",dialect:{artifactKind:"",standard:"",subset:""}}};expect(await restore(await bytes(expected))).toEqual(expected)});
for(const hex of fixture.binary64Words)test("Shooting every owned geometry field retains raw binary64 "+hex,async()=>{const expected=snapshot(),bits=BigInt("0x"+hex),word={bits},a=expected.assets[0]!,c=expected.savedCameras[0]!.camera,s=expected.scene;a.origin=[word,word,word];a.orientation=[word,word,word,word];a.scale=[word,word,word];c.position=[word,word,word];c.target=[word,word,word];c.zoom=word;c.fov=word;c.up=[word,word,word];s.sun.azimuth=word;s.sun.elevation=word;s.sun.intensity=word;s.ambient.intensity=word;s.shadow.opacity=word;s.shadow.softness=word;s.material.metalness=word;s.material.roughness=word;s.material.emissiveIntensity=word;const db=Database.deserialize(await bytes(expected),{safeIntegers:true});try{const independent=Buffer.alloc(8);independent.writeBigUInt64BE(bits);const number=independent.readDoubleBE(),kind=Number.isNaN(number)?"nan":number===Infinity?"positiveInfinity":number===-Infinity?"negativeInfinity":"finite";expect(db.query("SELECT fov_bits,fov_class FROM shooting_saved_camera WHERE ordinal=0").get()).toEqual({fov_bits:BigInt.asIntN(64,bits),fov_class:kind});expect(await restore(new Uint8Array(db.serialize()))).toEqual(expected)}finally{db.close()}});
test("Shooting independent edits renumber entities and change exact persisted fields",async()=>{const expected=snapshot(),db=Database.deserialize(await bytes(expected));try{db.run("UPDATE shooting_document SET active_asset_id='edited'");db.run("UPDATE shooting_asset SET id=id+99,name='renamed'");db.run("UPDATE shooting_saved_camera SET id=id+99");db.run("UPDATE shooting_shot SET id=id+99,camera_id=''");db.run("UPDATE shooting_layer_mapping SET id=id+99,shot=shot+99");db.run("UPDATE shooting_section SET id=id+99,shot=shot+99");db.run("UPDATE shooting_emblem SET id=id+99,artifact_id='new target'");expected.activeAssetId="edited";for(const a of expected.assets)a.name="renamed";for(const shot of expected.shots)shot.cameraId="";expected.emblem!.target.artifactId="new target";expect(await restore(new Uint8Array(db.serialize()))).toEqual(expected)}finally{db.close()}});
for(const[index,sql]of fixture.malformedSql.entries())test("Shooting independent malformed ownership words widths and ordinals refuse case "+index,async()=>{const db=Database.deserialize(await bytes(snapshot()));try{db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(restore(new Uint8Array(db.serialize()))).rejects.toThrow()}finally{db.close()}});
test("Shooting exact complete row count admits equality and refuses one below",async()=>{const expected=snapshot();await expect(own.shootingSnapshotToSqliteDatabase(expected,{maxRows:12})).resolves.toBeDefined();await expect(own.shootingSnapshotToSqliteDatabase(expected,{maxRows:11})).rejects.toThrow()});
test("Shooting value and file budgets bound real owned text",async()=>{const expected=snapshot(),db=await own.shootingSnapshotToSqliteDatabase(expected);await expect(own.shootingSnapshotFromSqliteDatabase(db,{maxValueBytes:1})).rejects.toThrow();await expect(exportSqliteDatabase(db,{maxFileBytes:fixture.control.tinyFileBytes})).rejects.toThrow();expected.scene.background="😀".repeat(fixture.control.largeTextBytes);await expect(own.shootingSnapshotToSqliteDatabase(expected,{maxValueBytes:fixture.control.maxOwnedBytes})).rejects.toThrow()});
for(const phase of["projectSnapshot","reconstructSnapshot"]as const)test("Shooting cancellation interrupts "+phase+" inside actual asset ownership",async()=>{const expected=snapshot();expected.assets=Array.from({length:fixture.control.collectionLength},()=>structuredClone(expected.assets[0]!));const db=await own.shootingSnapshotToSqliteDatabase(expected),controller=new AbortController();let reached=false;const options:ArtifactSqliteOptions={signal:controller.signal,onProgress:event=>{if(event.phase===phase&&event.completed>=256){reached=true;controller.abort()}}};await expect(phase==="projectSnapshot"?own.shootingSnapshotToSqliteDatabase(expected,options):own.shootingSnapshotFromSqliteDatabase(db,options)).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true);const initial=new AbortController();initial.abort();await expect(phase==="projectSnapshot"?own.shootingSnapshotToSqliteDatabase(snapshot(),{signal:initial.signal}):own.shootingSnapshotFromSqliteDatabase(db,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled")});

/** 🔬️ Reads every handwritten neutral SQL cell with a separate physical SQLite implementation. */
async function shootingCompleteIndependentOracle(input:Uint8Array,mode:string):Promise<Uint8Array>{
 const script="import{Database}from'bun:sqlite';import{deepStrictEqual,ok}from'node:assert';\nconst expected=await Bun.file(process.argv[1]).json(),mode=process.argv[2],encoding=process.argv[3];\nconst database=Database.deserialize(new Uint8Array(await Bun.stdin.arrayBuffer()),{safeIntegers:true});\nconst names=expected.tables.map(table=>table.name).sort(),metadata=expected.metadata;\nfunction verify(){\n deepStrictEqual(database.query('PRAGMA integrity_check').all(),[{integrity_check:'ok'}]);deepStrictEqual(database.query('PRAGMA foreign_key_check').all(),[]);\n const roster=names.slice();if(encoding!=='none'){ok(['binary','text'].includes(encoding));roster.push(metadata.table);deepStrictEqual(database.query('PRAGMA table_info('+metadata.table+')').all().map(row=>row.name),metadata.columns);const actual=database.query('SELECT '+metadata.columns.join(',')+' FROM '+metadata.table+' ORDER BY id').all().map(row=>metadata.columns.map(column=>typeof row[column]==='bigint'?Number(row[column]):row[column]));deepStrictEqual(actual,metadata.rowsByEncoding[encoding==='binary'?'Binary':'Text']);}\n deepStrictEqual(database.query(\"SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name\").all().map(row=>row.name),roster.sort());\n let totalRows=0,totalCells=0;\n for(const table of expected.tables){\n  deepStrictEqual(database.query('PRAGMA table_info('+table.name+')').all().map(row=>row.name),table.columns);\n  const ordered=table.columns.includes('ordinal'),rows=database.query('SELECT rowid AS __rowid,'+table.columns.join(',')+' FROM '+table.name+' ORDER BY '+(ordered?'ordinal':'id')).all();\n  deepStrictEqual(rows.length,table.count);deepStrictEqual(new Set(rows.map(row=>String(row.id))).size,rows.length);\n  const values=rows.map((row,index)=>{\n   ok(row.id>0n);deepStrictEqual(row.__rowid,row.id);\n   if(ordered)deepStrictEqual(row.ordinal,BigInt(index));\n   let identity;if(table.name==='shooting_document'){deepStrictEqual(row.id,1n);identity='document';}else if(table.name==='shooting_scene'){deepStrictEqual(row.id,1n);identity='scene';}else if(table.name==='shooting_emblem')identity='emblem';else identity=({shooting_asset:'asset',shooting_saved_camera:'camera',shooting_shot:'shot',shooting_layer_mapping:'mapping',shooting_section:'section'})[table.name]+(row.ordinal??index);\n   return table.columns.map(column=>{const value=row[column];if(column==='id')return identity;if(column==='document_id'){deepStrictEqual(value,1n);return'document';}if(column==='shot'){deepStrictEqual(value,1n);return'shot0';}if(value===null)return null;if(column.endsWith('_bits'))return String(value);if(typeof value==='bigint')return Number(value);if(typeof value==='number'&&value===0)return 0;return value;});\n  });\n  deepStrictEqual(values,table.rows,table.name+' all semantic cells');totalRows+=rows.length;totalCells+=rows.length*table.columns.length;\n }\n deepStrictEqual(totalRows,expected.totalRows);deepStrictEqual(totalCells,expected.totalCells);\n \n}\nfunction edited(){const table=expected.tables.find(table=>table.name===expected.edit.table);deepStrictEqual(table.rows[0],expected.edit.before);table.rows[0]=expected.edit.after;}\ntry{if(mode==='edited'){edited();verify();}else{verify();if(mode==='edit'){deepStrictEqual(Number(database.query(\"UPDATE shooting_asset SET origin_x=8.0,origin_x_bits=4620693217682128896,origin_x_class='finite' WHERE document_id=1 AND ordinal=0\").run().changes),1);deepStrictEqual(database.query('SELECT origin_x,origin_x_bits,origin_x_class FROM shooting_asset WHERE document_id=1 AND ordinal=0').get(),{origin_x:8,origin_x_bits:4620693217682128896n,origin_x_class:'finite'});edited();verify();}else deepStrictEqual(mode,'original');}await Bun.write(Bun.stdout,database.serialize());}finally{database.close();}";
 const child=Bun.spawn([process.execPath,"-e",script,shootingIndependentFixturePath(new URL("./🧫️fixtures/🔬️independent/🔣️.json",import.meta.url)),mode,"none"],{stdin:input,stdout:"pipe",stderr:"pipe"});
 const[output,diagnostics,status]=await Promise.all([new Response(child.stdout).arrayBuffer(),new Response(child.stderr).text(),child.exited]);if(status!==0)throw Error(diagnostics);console.error(diagnostics);return new Uint8Array(output);
}
test("Shooting all independent SQL cells and coherent geometry edit preserve the full owner",async()=>{
 const original=snapshot(),expected=snapshot();expected.assets[0]!.origin[0]=binary64(8);
 const edited=await shootingCompleteIndependentOracle(await bytes(original),"edit"),actual=await restore(edited);expect(actual).toEqual(expected);
 await shootingCompleteIndependentOracle(await bytes(actual),"edited");
});

test("Shooting drawing fields share one order and every document facet owns emblem", async () => {
  const artifact = await Bun.file(new URL("../../../../🧬️schema/🔣️.json", import.meta.url)).json();
  const drawing = Object.keys(artifact.$defs.ShootingDrawing.properties);
  const facets = [
    "../../../../🧬️schema",
    "../../../../🧬️schema/📸️snapshot",
    "../../../../🧬️schema/🧬️mutations",
    "../../../../🧬️schema/🔺️diff",
  ];
  for (const facet of facets) {
    const document = parse(await Bun.file(new URL(`${facet}/🔗️.graphql`, import.meta.url)).text());
    const type = document.definitions.find(definition => definition.kind === Kind.OBJECT_TYPE_DEFINITION && definition.name.value === "ShootingDrawing");
    expect(type?.kind).toBe(Kind.OBJECT_TYPE_DEFINITION);
    if (type?.kind === Kind.OBJECT_TYPE_DEFINITION) expect(type.fields?.map(field => field.name.value)).toEqual(drawing);
  }
  const roots = [
    ["../../../../🧬️schema", "ShootingArtifact"],
    ["../../../../🧬️schema/📸️snapshot", "ShootingSnapshot"],
    ["../../../../🧬️schema/🔺️diff", "ShootingDiff"],
    ["../../../../🧬️schema/🧬️mutations", "ShootingMutation"],
  ] as const;
  for (const [facet, name] of roots) {
    const document = parse(await Bun.file(new URL(`${facet}/🔗️.graphql`, import.meta.url)).text());
    const type = document.definitions.find(definition => definition.kind === Kind.OBJECT_TYPE_DEFINITION && definition.name.value === name);
    expect(type?.kind).toBe(Kind.OBJECT_TYPE_DEFINITION);
    if (type?.kind === Kind.OBJECT_TYPE_DEFINITION) expect(type.fields?.some(field => field.name.value === "emblem")).toBe(true);
    const proto = await Bun.file(new URL(`${facet}/🛰️.proto`, import.meta.url)).text();
    expect(proto).toContain("emblem");
  }
});
