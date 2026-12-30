import {parseEn1998Mutation} from "../../../../🧬️schema/🧬️mutations/🟦️.ts";
import{expect,test}from"bun:test";
import{semioSchemaAjvV1}from"@semio-tech/framework/schema/oracles/validator";
import{ownIeee754Fixture,countIeee754FixtureScalars}from"@semio-tech/framework/io/sqlite-snapshot/testing/semantic-extent";
import fixture from"./🧫️fixtures/🔣️.json";
import designCases from "./🧫️fixtures/📋️design-cases.json";
import coverage from"./🧫️fixtures/📐️coverage.json";
import endLapRotation from "../../../../🧪️tests/🧫️fixtures/frp-end-lap-total-rotation.json";
import schema from"../../../../🧬️schema/📸️snapshot/🔣️.json";
import artifactSchema from"../../../../🧬️schema/🔣️.json";
import*as owner from"../🟦️.ts";
test("EN1998 owning facade exposes both complete semantic SQLite directions",()=>{expect(Object.hasOwn(owner,"en1998SnapshotToSqliteDatabase")).toBe(true);expect(Object.hasOwn(owner,"en1998SnapshotFromSqliteDatabase")).toBe(true)});
test("EN1998 independent snapshot schema retains the complete native subject with its closed annex",()=>{const validate=semioSchemaAjvV1({strict:true}).compile(schema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true)});
test("EN1998 artifact-root schema agrees with the exact current site and every closed nested record",()=>{const validate=semioSchemaAjvV1({strict:true}).compile(artifactSchema);expect(validate(fixture),JSON.stringify(validate.errors)).toBe(true)});
test("EN1998 owned site choices remain closed",()=>{const validate=semioSchemaAjvV1({strict:true}).compile(schema);for(const field of["deGroundCombo"] as const){const value=structuredClone(fixture);value.annex="De";value.site[field]="unknown";expect(validate(value)).toBe(false)}});
test("EN1998 schema enforces every native unsigned8 member counterexample",()=>{const validate=semioSchemaAjvV1({strict:true}).compile(schema);for(const steelSectionClass of[-1,0.5,256]){const value=structuredClone(fixture);value.annex="De";value.buildings[0]!.members[0]!.steelSectionClass=steelSectionClass;expect(validate(value)).toBe(false)}});

import {Database} from "bun:sqlite";
import {Buffer} from "node:buffer";
import controls from "./🧫️fixtures/🎛️control.json";
import words from "./🧫️fixtures/🔢️binary64.json";
import choices from "./🧫️fixtures/🛂️choices.json";
import { EN1998_SQLITE_SCHEMA, en1998SnapshotToSqliteDatabase, en1998SnapshotFromSqliteDatabase, type En1998SqliteSnapshot } from "../🟦️.ts";
import {binary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
function ownedFixture():En1998SqliteSnapshot{return ownIeee754Fixture(fixture,schema)as En1998SqliteSnapshot}
function everyWord(value:unknown,word:Binary64):void{if(value===null||typeof value!=="object")return;for(const[key,child]of Object.entries(value)){if(child!==null&&typeof child==="object"&&"bits"in child)Object.assign(value,{[key]:word});else everyWord(child,word)}}
function nativeWord(value:number):bigint{const bytes=Buffer.alloc(8);bytes.writeDoubleBE(value);return bytes.readBigUInt64BE()}
test("EN1998 independent SQLite queries complete seismic ownership and authoritative edits",async()=>{
 const expected=ownedFixture(),database=await en1998SnapshotToSqliteDatabase(expected);expect(EN1998_SQLITE_SCHEMA).toBe(await Bun.file(new URL("../🗄️.sql",import.meta.url)).text());expect(await en1998SnapshotFromSqliteDatabase(database)).toEqual(expected);
 const db=Database.deserialize(await exportSqliteDatabase(database));try{
  expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
  expect(db.query("SELECT b.ordinal,s.ordinal AS storey,v.ordinal AS variable,v.qk_n,m.steel_section_class FROM en1998_building b JOIN en1998_system y ON y.building_id=b.id JOIN en1998_storey s ON s.building_id=b.id JOIN en1998_storey_variable v ON v.storey_id=s.id JOIN en1998_member m ON m.building_id=b.id").all()).toEqual([{ordinal:0,storey:0,variable:0,qk_n:fixture.buildings[0]!.storeys[0]!.variables[0]!.qkN,steel_section_class:255}]);
  for(const suffix of["bridge","tower"]){expect(db.query("SELECT v.ordinal FROM en1998_"+suffix+" p JOIN en1998_"+suffix+"_variable v ON v."+suffix+"_id=p.id").all()).toEqual([{ordinal:0}])}
  for(const suffix of["assessment","silo","tank","foundation","retaining_wall","soil_layer","diaphragm","accelerogram","pier","bearing","joint"])expect(db.query("SELECT ordinal FROM en1998_"+suffix).all()).toEqual([{ordinal:0}]);
  db.run("UPDATE en1998_site SET s_ap_r=1,s_ap_r_ieee754_bits=?,s_ap_r_ieee754_class='finite',a_gr=0.625,a_gr_ieee754_bits=?,a_gr_ieee754_class='finite',de_ground_combo='A-R'",[BigInt.asIntN(64,nativeWord(1)),BigInt.asIntN(64,nativeWord(0.625))]);db.run("UPDATE en1998_building SET name=?",["Geändert 世界\u0000"]);db.run("UPDATE en1998_storey_variable SET qk_n=-0.25,qk_n_ieee754_bits=?,qk_n_ieee754_class='finite'",[BigInt.asIntN(64,nativeWord(-0.25))]);db.run("UPDATE en1998_member SET steel_section_class=0,detailing_compatible_with_q=1");db.run("UPDATE en1998_foundation SET building_logical_id='another unresolved'");expected.site.aGr={bits:nativeWord(0.625)};expected.site.sApR={bits:nativeWord(1)};expected.site.deGroundCombo="A-R";expected.buildings[0]!.name="Geändert 世界\u0000";expected.buildings[0]!.storeys[0]!.variables[0]!.qkN={bits:nativeWord(-0.25)};expected.buildings[0]!.members[0]!.steelSectionClass=0;expected.buildings[0]!.members[0]!.detailingCompatibleWithQ=true;expected.foundations[0]!.supportedBuildingId="another unresolved";expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
 }finally{db.close()}
});
for(const text of words.ieee754Binary64Bits)test("EN1998 every numeric domain retains independent binary64 word "+text,async()=>{
 const expected=ownedFixture(),word={bits:BigInt(text)};everyWord(expected,word);const db=Database.deserialize(await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected)),{safeIntegers:true});try{
  const bytes=Buffer.alloc(8);bytes.writeBigUInt64BE(word.bits);const scalar=bytes.readDoubleBE();let checked=0;for(const suffix of coverage.scalarTables){const name="en1998_"+suffix,columns=db.query("PRAGMA table_info("+name+")").all() as {name:string}[];for(const column of columns.filter(c=>c.name.endsWith("_ieee754_bits"))){const field=column.name.slice(0,-13);for(const row of db.query("SELECT "+field+" AS value,"+column.name+" AS bits FROM "+name).all() as {value:number|null;bits:bigint}[]){expect(BigInt.asUintN(64,row.bits)).toBe(word.bits);expect(row.value).toBe(Number.isNaN(scalar)?null:scalar);checked++}}}expect(checked).toBe(coverage.scalarWords);expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
 }finally{db.close()}
});
for(const deGroundCombo of choices.deGroundCombo)test("EN1998 native ground combination "+deGroundCombo,async()=>{const expected=ownedFixture();expected.site.deGroundCombo=deGroundCombo as typeof expected.site.deGroundCombo;expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected))))).toEqual(expected)});
test("EN1998 empty ordered domains retain mandatory document and site",async()=>{const {statedZeros:_,...held}=ownedFixture(),expected={...held,buildings:[],bridges:[],assessments:[],silos:[],tanks:[],foundations:[],retainingWalls:[],towers:[],placements:[],soilLayers:[],diaphragms:[],accelerograms:[],piers:[],bearings:[],joints:[],tieBeams:[],slopes:[],isolationSystems:[],pierBases:[],criticalRegions:[]},database=await en1998SnapshotToSqliteDatabase(expected);expect(database.tables.length).toBe(coverage.tableCount);expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)))).toEqual(expected)});
test("EN1998 rejects malformed mandatory site choices unsigned widths booleans parents ordinals and words",async()=>{
 const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(ownedFixture()));const edits=["UPDATE en1998_site SET s_ap_r_ieee754_class='nan'","UPDATE en1998_site SET de_ground_combo='unknown'","UPDATE en1998_site SET document_id=99","UPDATE en1998_member SET steel_section_class=256","UPDATE en1998_member SET steel_section_class=-1","UPDATE en1998_member SET detailing_compatible_with_q=2","UPDATE en1998_building SET plan_regular=-1","UPDATE en1998_storey SET correlated_occupancy=2","UPDATE en1998_bridge_variable SET category='traffic'","UPDATE en1998_tower SET is_chimney=2","UPDATE en1998_site SET a_gr_ieee754_class='nan'","UPDATE en1998_pier SET stiffness_basis='unknown'","UPDATE en1998_assessment SET analysis_method='unknown'","DELETE FROM en1998_document","DELETE FROM en1998_site"];
 for(const[table,parent]of[["building","document"],["system","building"],["storey","building"],["storey_variable","storey"],["member","building"],["bridge","document"],["bridge_variable","bridge"],["assessment","document"],["silo","document"],["tank","document"],["foundation","document"],["retaining_wall","document"],["tower","document"],["tower_variable","tower"],["soil_layer","document"],["diaphragm","document"],["accelerogram","document"],["pier","document"],["bearing","document"],["joint","document"]]){edits.push("UPDATE en1998_"+table+" SET "+parent+"_id=99","UPDATE en1998_"+table+" SET ordinal=9")}
 for(const sql of edits){const db=Database.deserialize(bytes);try{db.run("PRAGMA foreign_keys=OFF");db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}
 const snapshot=ownedFixture();snapshot.buildings[0]!.members[0]!.steelSectionClass=0.5;await expect(en1998SnapshotToSqliteDatabase(snapshot)).rejects.toThrow();await expect(en1998SnapshotToSqliteDatabase(ownedFixture(),{maxRows:1})).rejects.toThrow();
});
test("EN1998 nested variable collections and owned text support cancellation and bounded copies",async()=>{
 const expected=ownedFixture(),initial=new AbortController();initial.abort();await expect(en1998SnapshotToSqliteDatabase(expected,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");const database=await en1998SnapshotToSqliteDatabase(expected);await expect(en1998SnapshotFromSqliteDatabase(database,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");expected.buildings[0]!.storeys[0]!.variables=Array.from({length:controls.entityCount},()=>({...expected.buildings[0]!.storeys[0]!.variables[0]!}));const large=await en1998SnapshotToSqliteDatabase(expected);
 for(const phase of["projectSnapshot","reconstructSnapshot"] as const){const c=new AbortController();let reached=false;const options={signal:c.signal,onProgress:(event:{phase:string;completed:number})=>{if(event.phase===phase&&event.completed>=controls.cancelAt){reached=true;c.abort()}}};await expect(phase==="projectSnapshot"?en1998SnapshotToSqliteDatabase(expected,options):en1998SnapshotFromSqliteDatabase(large,options)).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true)}
 expected.buildings[0]!.name="x".repeat(controls.largeTextBytes);await expect(en1998SnapshotToSqliteDatabase(expected,{maxValueBytes:controls.largeTextBytes-1})).rejects.toThrow();const c=new AbortController();let reached=false;await expect(en1998SnapshotToSqliteDatabase(expected,{signal:c.signal,onProgress:event=>{if(event.phase==="projectSnapshot"&&event.completed>0&&event.total===0){reached=true;c.abort()}}})).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true);
});

import diffRecordFixture from "../../../../🧪️tests/🧫️fixtures/🔺️diff/🔣️.json";
test("EN1998 diff records retain the neutral empty delta and authored record roles",async()=>{
 expect(semioSchemaAjvV1({strict:true}).compile({type:"object",additionalProperties:false})(diffRecordFixture.empty)).toBe(true);
 for(const [index,path] of ["../../../../🧬️schema/🔺️diff/🦀️.rs","../../../../🧬️schema/🦀️.rs"].entries()){
  const source=await Bun.file(new URL(path,import.meta.url)).text();
  expect(source).toContain("semio_framework_dsl_record_derive::DslRecord");
  expect(source).toContain("pub struct "+diffRecordFixture.recordOwners[index]);
 }
});

test("EN1998 complete scalar coverage follows the canonical schema",()=>{expect(countIeee754FixtureScalars(fixture,schema)).toBe(coverage.scalarWords);expect(coverage.scalarTables.length+coverage.nonScalarTables.length).toBe(coverage.tableCount)});
test("EN1998 closed annex and member choices are enforced at both SQLite boundaries",async()=>{
 const validate=semioSchemaAjvV1({strict:true}).compile(schema);
 for(const annex of coverage.invalidAnnex){expect(validate({...fixture,annex})).toBe(false);await expect(en1998SnapshotToSqliteDatabase({...ownedFixture(),annex} as never)).rejects.toThrow()}
 for(const role of coverage.invalidMemberKind){const input=ownedFixture(),wire=structuredClone(fixture);Object.assign(input.buildings[0]!.members[0]!,{role});Object.assign(wire.buildings[0]!.members[0]!,{role});expect(validate(wire)).toBe(false);await expect(en1998SnapshotToSqliteDatabase(input)).rejects.toThrow()}
 const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(ownedFixture()));
 for(const[table,column,values]of[["document","annex",coverage.invalidAnnex],["member","role",coverage.invalidMemberKind]]as const)for(const value of values){const db=Database.deserialize(bytes);try{db.run("PRAGMA ignore_check_constraints=ON");db.run("UPDATE en1998_"+table+" SET "+column+"=?",[value]);await expect(en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}
});

test("EN1998 project design cases round-trip through the canonical archive", async () => {
 const authored = {...fixture,cases:designCases};
 const check = semioSchemaAjvV1({strict:true}).compile(schema);
 expect(check(authored),JSON.stringify(check.errors)).toBe(true);
 const expected = ownIeee754Fixture(authored,schema) as En1998SqliteSnapshot;
 const bytes = await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected));
 expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db = Database.deserialize(bytes);
 try {
  expect(db.query("SELECT entry_id FROM en1998_case ORDER BY ordinal").all()).toEqual([
   {entry_id:"C98-11"},{entry_id:"C98-12"},{entry_id:"C98-19"},{entry_id:"C98-22"},{entry_id:"C98-23"},
  ]);
  expect(db.query("SELECT count(*) AS count FROM en1998_case_number").get()).toEqual({count:32});
  expect(db.query("SELECT count(*) AS count FROM en1998_case_text").get()).toEqual({count:8});
  expect(db.query("SELECT n.value AS ratio FROM en1998_case_number n JOIN en1998_case c ON n.case_id=c.id WHERE c.entry_id=? AND n.logical_id=?")
   .get("C98-19","pipe_deformation_global")).toEqual({ratio:0.85});
  expect(db.query("SELECT t.value AS soil FROM en1998_case_text t JOIN en1998_case c ON t.case_id=c.id WHERE c.entry_id=? AND t.logical_id=?")
   .get("C98-22","pipe_fault_soil")).toEqual({soil:"different"});
  expect(db.query("SELECT n.value AS pressure FROM en1998_case_number n JOIN en1998_case c ON n.case_id=c.id WHERE c.entry_id=? AND n.logical_id=?")
   .get("C98-23","silo_pressure_static")).toEqual({pressure:10000});
 } finally { db.close(); }
});

test("EN1998 silo anchor resistance evidence survives the project archive", async () => {
 const authored={...fixture,cases:[{id:"silo-anchor",entryId:"C98-30",labelEn:"Silo anchorage",labelDe:"Siloverankerung",numbers:[{id:"silo_anchor_resistance",value:100000},{id:"silo_anchor_structure",value:125000},{id:"silo_anchor_foundation",value:150000}],texts:[{id:"silo_anchor_basis",value:"confirmed"},{id:"silo_anchor_source",value:"calculation R-17"}]}]};
 const validate=semioSchemaAjvV1({strict:true}).compile(schema);expect(validate(authored),JSON.stringify(validate.errors)).toBe(true);
 const insertion={mutation:"insertCase" as const,index:0,case:authored.cases[0]!}; expect(parseEn1998Mutation(insertion)).toEqual(insertion);
 const edit={mutation:"changeCaseNumber" as const,caseId:"silo-anchor",key:"silo_anchor_structure",value:125000}; expect(parseEn1998Mutation(edit)).toEqual(edit);
 const expected=ownIeee754Fixture(authored,schema) as En1998SqliteSnapshot;
 const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected));
 expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db=Database.deserialize(bytes);
 try {
  expect(db.query("SELECT n.value AS resistance FROM en1998_case_number n JOIN en1998_case c ON n.case_id=c.id WHERE c.entry_id=? AND n.logical_id=?").get("C98-30","silo_anchor_structure")).toEqual({resistance:125000});
  expect(db.query("SELECT t.value AS source FROM en1998_case_text t JOIN en1998_case c ON t.case_id=c.id WHERE c.entry_id=? AND t.logical_id=?").get("C98-30","silo_anchor_source")).toEqual({source:"calculation R-17"});
 } finally {db.close()}
});

test("EN1998 rounded rectangular splice evidence survives the project archive",async()=>{
 const authored={...fixture,cases:[{id:"rect-splice",entryId:"C98-31",labelEn:"Rectangular splice",labelDe:"Rechteckiger Stoß",numbers:[{id:"rect_splice_width",value:300},{id:"rect_splice_height",value:400},{id:"rect_splice_radius",value:20},{id:"frp_splice_bar_area",value:314},{id:"frp_splice_strength",value:450},{id:"frp_splice_perimeter",value:1200},{id:"frp_splice_count",value:8},{id:"frp_splice_bar_diameter",value:20},{id:"frp_splice_cover",value:30},{id:"frp_splice_length",value:500},{id:"frp_splice_existing",value:0.2},{id:"frp_splice_modulus",value:200000}],texts:[{id:"rect_splice_basis",value:"confirmed"}]}]};
 const validate=semioSchemaAjvV1({strict:true}).compile(schema);expect(validate(authored),JSON.stringify(validate.errors)).toBe(true);
 const insertion={mutation:"insertCase" as const,index:0,case:authored.cases[0]!};expect(parseEn1998Mutation(insertion)).toEqual(insertion);
 const expected=ownIeee754Fixture(authored,schema) as En1998SqliteSnapshot;const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected));expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db=Database.deserialize(bytes);try{expect(db.query("SELECT n.value AS radius FROM en1998_case_number n JOIN en1998_case c ON n.case_id=c.id WHERE c.entry_id=? AND n.logical_id=?").get("C98-31","rect_splice_radius")).toEqual({radius:20})}finally{db.close()}
});

test("EN1998 documented effective FRP stress survives the project archive",async()=>{
 const authored={...fixture,cases:[{id:"effective-frp",entryId:"C98-32",labelEn:"Effective FRP",labelDe:"Wirksamer Faserverbund",numbers:[{id:"effective_frp_width",value:300},{id:"effective_frp_height",value:400},{id:"effective_frp_radius",value:20},{id:"effective_frp_thickness",value:1.2},{id:"effective_frp_modulus",value:165000},{id:"effective_frp_strength",value:3000},{id:"effective_frp_concrete",value:30}],texts:[{id:"effective_frp_basis",value:"confirmed"},{id:"effective_frp_source",value:"record A"},{id:"effective_frp_material",value:"carbon"}]}]};
 const validate=semioSchemaAjvV1({strict:true}).compile(schema);expect(validate(authored),JSON.stringify(validate.errors)).toBe(true);const insertion={mutation:"insertCase" as const,index:0,case:authored.cases[0]!};expect(parseEn1998Mutation(insertion)).toEqual(insertion);
 const expected=ownIeee754Fixture(authored,schema) as En1998SqliteSnapshot;const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected));expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db=Database.deserialize(bytes);try{expect(db.query("SELECT t.value AS source FROM en1998_case_text t JOIN en1998_case c ON t.case_id=c.id WHERE c.entry_id=? AND t.logical_id=?").get("C98-32","effective_frp_source")).toEqual({source:"record A"})}finally{db.close()}
});

test("EN1998 FRP end-lap verification retains its rotation components through the project archive", async () => {
 const [design] = endLapRotation;
 if (!design) throw new Error("Missing documented end-lap fixture");
 const endLap = {
  id: "frp-end-lap",
  entryId: "C98-66",
  labelEn: "FRP end-lap chord rotation",
  labelDe: "Faserverbund-Endstoßrotation",
  numbers: [
   { id: "lap_rotation_length", value: design.lap },
   { id: "lap_rotation_wrap", value: design.wrap },
   { id: "lap_rotation_bar", value: design.bar },
   { id: "lap_rotation_yield", value: design.steel_yield },
   { id: "lap_rotation_concrete", value: design.concrete },
   { id: "lap_rotation_confinement", value: design.confinement },
   { id: "lap_rotation_bars", value: design.bars },
   { id: "lap_total_yield", value: design.yield_rotation },
   { id: "lap_total_plastic", value: design.plastic_rotation },
   { id: "lap_total_demand", value: design.demand },
  ],
  texts: [
   { id: "lap_rotation_basis", value: design.lap_basis },
   { id: "lap_rotation_source", value: design.source },
   { id: "lap_total_basis", value: design.basis },
   { id: "lap_total_reference", value: design.reference },
  ],
 };
 const authored = { ...fixture, cases: [endLap] };
 const validate = semioSchemaAjvV1({ strict: true }).compile(schema);
 expect(validate(authored), JSON.stringify(validate.errors)).toBe(true);
 const insertion = { mutation: "insertCase", index: 0, case: endLap };
 expect(parseEn1998Mutation(insertion)).toEqual(insertion);
 const expected = ownIeee754Fixture(authored, schema) as En1998SqliteSnapshot;
 const bytes = await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected));
 expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const database = Database.deserialize(bytes);
 try {
  const values = database.query("SELECT n.logical_id AS id, n.value FROM en1998_case_number n JOIN en1998_case c ON n.case_id = c.id WHERE c.entry_id = ? AND n.logical_id LIKE 'lap_total_%' ORDER BY n.logical_id").all("C98-66");
  expect(values).toEqual([
   { id: "lap_total_demand", value: design.demand },
   { id: "lap_total_plastic", value: design.plastic_rotation },
   { id: "lap_total_yield", value: design.yield_rotation },
  ]);
  const reference = database.query("SELECT t.value FROM en1998_case_text t JOIN en1998_case c ON t.case_id = c.id WHERE c.entry_id = ? AND t.logical_id = ?").get("C98-66", "lap_total_reference");
  expect(reference).toEqual({ value: design.reference });
 } finally {
  database.close();
 }
});

test("EN1998 tank shell roster survives independent SQLite archive and ordered section replay",async()=>{
 const roster=(await import("./🧫️fixtures/tank-shell.json")).default;const source={...structuredClone(fixture),tankShellAssessments:roster};const validate=semioSchemaAjvV1({strict:true}).compile(schema);expect(validate(source),JSON.stringify(validate.errors)).toBe(true);
 const expected=ownIeee754Fixture(source,schema) as En1998SqliteSnapshot,bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);
 try{expect(db.query("SELECT a.logical_id AS assessment,a.tank_id AS tank,a.ordinal AS aord,s.logical_id AS section,s.ordinal AS sord,s.bottom_m AS bottom,s.top_m AS top FROM en1998_tank_shell_assessment a JOIN en1998_tank_shell_section s ON s.assessment_id=a.id ORDER BY a.ordinal,s.ordinal").all()).toEqual([{assessment:"shell-1",tank:"tank-id",aord:0,section:"base",sord:0,bottom:0,top:5},{assessment:"shell-1",tank:"tank-id",aord:0,section:"upper",sord:1,bottom:5,top:10}]);expect(db.query("SELECT count(*) AS n FROM en1998_tank_shell_assessment").get()).toEqual({n:2});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("EN1998 tank shell numeric words and structural ownership are enforced",async()=>{
 const roster=(await import("./🧫️fixtures/tank-shell.json")).default;
 for(const text of words.ieee754Binary64Bits){
  const expected=ownIeee754Fixture({...fixture,tankShellAssessments:roster},schema) as En1998SqliteSnapshot,word={bits:BigInt(text)};
  everyWord(expected.tankShellAssessments,word);
  const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes,{safeIntegers:true});
  try{
   let checked=0;
   for(const table of ["en1998_tank_shell_assessment","en1998_tank_shell_section"]){
    const columns=db.query("PRAGMA table_info("+table+")").all() as {name:string}[];
    for(const column of columns.filter(c=>c.name.endsWith("_ieee754_bits")))for(const row of db.query("SELECT "+column.name+" AS bits FROM "+table).all() as {bits:bigint}[]){expect(BigInt.asUintN(64,row.bits)).toBe(word.bits);checked++}
   }
   expect(checked).toBe(22);
   expect(await en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  }finally{db.close()}
 }
 const input=ownIeee754Fixture({...fixture,tankShellAssessments:roster},schema) as En1998SqliteSnapshot;
 const bytes=await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(input));
 for(const sql of ["UPDATE en1998_tank_shell_assessment SET document_id=99","UPDATE en1998_tank_shell_assessment SET ordinal=9","UPDATE en1998_tank_shell_section SET assessment_id=99","UPDATE en1998_tank_shell_section SET ordinal=9"]){
  const db=Database.deserialize(bytes);try{db.run("PRAGMA foreign_keys=OFF");db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(en1998SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}
 }
});

/** 🚦️ An independent SQLite engine accepts exactly the vocabulary of every choice column and refuses an unknown word. */
test("EN1998 every choice column is closed in the database itself",async()=>{
 const roster=(await import("./🧫️fixtures/tank-shell.json")).default;
 const expected=ownIeee754Fixture({...fixture,tankShellAssessments:roster},schema) as En1998SqliteSnapshot;
 const db=Database.deserialize(await exportSqliteDatabase(await en1998SnapshotToSqliteDatabase(expected)));
 try{
  for(const[table,column,words]of choices.columns as [string,string,string[]][]){
   expect(db.query("SELECT count(*) AS count FROM "+table).get(),table).not.toEqual({count:0});
   for(const word of words)db.query("UPDATE "+table+" SET "+column+"=?").run(word);
   for(const word of["unknown",""])expect(()=>db.query("UPDATE "+table+" SET "+column+"=?").run(word),table+"."+column).toThrow("CHECK constraint failed");
  }
 }finally{db.close()}
});
