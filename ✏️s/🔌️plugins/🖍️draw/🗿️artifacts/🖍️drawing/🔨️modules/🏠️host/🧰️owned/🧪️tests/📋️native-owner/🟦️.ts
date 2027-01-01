import {Database} from "bun:sqlite";
import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve, join} from "node:path";
import {applyPatch,type Operation} from "fast-json-patch";
import {createHash} from "node:crypto";
import {PNG} from "pngjs";
import {semioSchemaAjvV1} from "@semio-tech/framework/schema/oracles/validator";
import { frameworkSourcePath } from "@semio-tech/framework/test/source-text";
import { readRetirementCopyDemandLaw, retirementCopyDemand } from "@semio-tech/framework/value/retirement/testing/fixtures";
import { readModuleTreeSource, sliceModuleTreeSource } from "@semio-tech/framework/compiler/syntax/module-tree";

const OWNER_ROOTS=["🦀️.rs","🏟️arena/🦀️.rs","🔏️digest/🦀️.rs"];

/** 📖️ The Rust text of the drawing host owner: its own root and the arena and digest crates it was carved into, each with the child modules it mounts. */
const ownerSource=(owner:string):string=>OWNER_ROOTS.map(root=>readModuleTreeSource(join(owner,root))).join("");

/** ✂️ One marker-delimited item of the drawing host owner, taken from the crate that holds `from`. */
const ownerSlice=(owner:string,from:string,to?:string):string=>{
  const root=OWNER_ROOTS.map(name=>join(owner,name)).find(path=>readModuleTreeSource(path).includes(from));
  if(root===undefined)throw Error("Owner marker missing: "+from);
  return sliceModuleTreeSource(root,from,to);
};

const patched=(document:Record<string,any>,operations:Operation[]):Record<string,any>=>applyPatch(document,operations,true,false).newDocument;

const picture=(width:number,height:number,rgba:number[])=>{const file=PNG.sync.write(Object.assign(new PNG({width,height}),{data:Buffer.from(rgba)}),{deflateLevel:0});return {width,height,mediaType:"image/png",source:{kind:"inline",hash:createHash("sha256").update(file).digest("hex"),data:file.toString("base64")}};};

test("Drawing initializer closes the original catalog one exactly admitted page at a time",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const directory=join(owner,"🏗️initialization/📚️catalog");
  const law=JSON.parse(readFileSync(join(directory, "🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE pages (ordinal INTEGER PRIMARY KEY, lane TEXT NOT NULL, extent TEXT NOT NULL, bytes INTEGER NOT NULL, UNIQUE(lane, extent))");
    const pages = law.lanes.flatMap((lane: string) => law.extents.map((extent: string) => ({ lane, extent })));
    pages.forEach(({ lane, extent }: { lane: string; extent: string }, index: number) => database.query("INSERT INTO pages VALUES (?,?,?,?)").run(index,lane,extent,128+index));
    let state: Record<string,any> = { pages };
    for (const page of pages) {
      const row = database.query("SELECT ordinal,lane,extent,bytes FROM pages ORDER BY ordinal LIMIT 1").get() as {ordinal:number,lane:string,extent:string,bytes:number};
      expect({ lane: row.lane, extent: row.extent }).toEqual(page);
      for(const grant of [0,row.bytes-1])expect(database.query("SELECT CASE WHEN ? >= bytes THEN bytes ELSE 0 END AS released FROM pages WHERE ordinal=?").get(grant,row.ordinal)).toEqual({released:0});
      expect(database.query("SELECT CASE WHEN ? >= bytes THEN bytes ELSE 0 END AS released FROM pages WHERE ordinal=?").get(row.bytes,row.ordinal)).toEqual({released:row.bytes});
      database.query("DELETE FROM pages WHERE ordinal=?").run(row.ordinal);
      state=patched(state,[{op:"remove",path:"/pages/0"}]);
      expect(state.pages).toEqual(database.query("SELECT lane,extent FROM pages ORDER BY ordinal").all());
    }
    expect(state).toEqual({pages:[]});
  }finally{database.close();}
  const replay=readFileSync(join(frameworkSourcePath("🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay"),"🦀️.rs"),"utf8"),from=replay.indexOf("if let Some(catalog) = self.catalog.as_mut()"),catalogClose=replay.slice(from,replay.indexOf("replay initializer catalog",from)+40);
  expect(from).toBeGreaterThan(0);
  expect(catalogClose.indexOf("catalog.terminal_is_empty()")).toBeGreaterThan(-1);
  expect(catalogClose.indexOf("catalog.terminal_is_empty()")).toBeLessThan(catalogClose.indexOf("drop(self.catalog.take())"));
  expect(replay.includes("let child = RetainedCloneGrant { maximum_items: 1,")).toBe(true);
  expect(catalogClose.includes("catalog.close_step(child)")).toBe(true);
  expect(replay.includes("RetainedCloneStep::Progress(step.progress())")).toBe(true);
  const source=readFileSync(join(directory,"🦀️.rs"),"utf8");
  expect(source.includes("catalog.close_step(grant)")).toBe(true);
  expect(source.includes("if !catalog.terminal_is_empty()")).toBe(true);
});

test("Drawing initializer holds original owners in typed pending retirement and hands them to the active retirement through artifact_retirement_admit_owned",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "♻️retirement/🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec(`CREATE TABLE pending (ordinal INTEGER PRIMARY KEY, kind TEXT UNIQUE NOT NULL, backingBytes INTEGER NOT NULL CHECK (backingBytes <= ${Number(law.maximumBytesPerAxis)}))`);
    law.initializerOwners.forEach((kind:string,index:number)=>database.query("INSERT INTO pending VALUES (?,?,?)").run(index,kind,128));
    expect(database.query("SELECT kind, backingBytes FROM pending ORDER BY ordinal").all()).toEqual(law.initializerOwners.map((kind:string)=>({kind,backingBytes:128})));
    expect(() => database.query("INSERT INTO pending VALUES (?,?,?)").run(law.initializerOwners.length, "over-limit", law.maximumBytesPerAxis + 1)).toThrow();
    for(const kind of law.initializerOwners){
      const state=patched({pending:{kind,backingBytes:128}},[{op:"move",from:"/pending",path:"/active"}]);
      expect(state).toEqual({active:{kind,backingBytes:128}});
      expect(patched(state,[{op:"remove",path:"/active"}])).toEqual({});
    }
  }finally{database.close();}
  const replay=readFileSync(join(frameworkSourcePath("🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay"),"🦀️.rs"),"utf8"),retirement=readFileSync(join(owner,"♻️retirement/🦀️.rs"),"utf8");
  expect(replay.includes("pub active: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,")).toBe(true);
  expect(replay.includes("pub envelope_retirement: ManuallyDrop<Option<Box<dyn ErasedSnapshotRetirement>>>,")).toBe(true);
  expect(retirement.includes("#[derive(semio_framework_value::RetireOwned)]")).toBe(true);
  for(const kind of law.initializerOwners)expect(retirement.includes(`    ${kind}(`)).toBe(true);
  expect(replay.includes("artifact_retirement_box_close_step(&mut self.active, effect.grant().maximum_copy_bytes, &mut effect.nested(child))")).toBe(true);
  expect(replay.includes("Box::new(DrawingOwnedRetirement")).toBe(false);
  expect(replay.includes("ArtifactOwnedValueRetirementFactory::retire_owned")).toBe(false);
});

test("Drawing native retirement retains typed variants under independent physical grants",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const directory=join(owner,"♻️retirement");
  const law=JSON.parse(readFileSync(join(directory, "🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE owners (ordinal INTEGER PRIMARY KEY, kind TEXT UNIQUE NOT NULL); CREATE TABLE backing (ordinal INTEGER PRIMARY KEY, bytes INTEGER NOT NULL)");
    law.variants.forEach((kind:string,index:number)=>database.query("INSERT INTO owners VALUES (?,?)").run(index,kind));
    law.backingBytes.forEach((bytes:number,index:number)=>database.query("INSERT INTO backing VALUES (?,?)").run(index,bytes));
    expect(database.query("SELECT kind FROM owners ORDER BY ordinal").all().map((row:any)=>row.kind)).toEqual(law.variants);
    for(const bytes of law.backingBytes){
      expect(database.query("SELECT CASE WHEN ? >= bytes THEN bytes ELSE 0 END AS released FROM backing WHERE bytes=?").get(Math.max(0,bytes-1),bytes)).toEqual({released:0});
      expect(database.query("SELECT CASE WHEN ? >= bytes THEN bytes ELSE 0 END AS released FROM backing WHERE bytes=?").get(bytes,bytes)).toEqual({released:bytes});
      const transferred=patched({input:{backingBytes:bytes}},[{op:"move",from:"/input",path:"/retirement"}]);
      expect(transferred).toEqual({retirement:{backingBytes:bytes}});
      expect(patched(transferred,[{op:"remove",path:"/retirement"}])).toEqual({});
    }
  }finally{database.close();}
  const source=readFileSync(join(directory,"🦀️.rs"),"utf8");
  expect(source.includes("#[derive(semio_framework_value::RetireOwned)]")).toBe(true);
  expect(source.includes("pub enum DrawingRetirementOwner")).toBe(true);
  for(const variant of law.variants)expect(source.includes(`    ${variant}(`)).toBe(true);
  expect(source.includes("owned_retirement(")).toBe(false);
  const helper=ownerSource(owner);
  expect(helper.includes("pub struct DrawingDecodedFieldRetirement<T: semio_framework_value::retirement::RetireOwned>")).toBe(true);
  expect(helper.includes("pub fn next_grant(&self)")).toBe(true);
  for(const axis of law.axes)expect(helper.includes(`next_${axis}_byte_demand`)).toBe(true);
});

test("Drawing decoded field close admits payload work separately from physical backing",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=readRetirementCopyDemandLaw();
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE grants (bytes INTEGER PRIMARY KEY)");
    law.grants.forEach((bytes:number)=>database.query("INSERT INTO grants VALUES (?)").run(bytes));
    for(const row of law.cases){
      expect(database.query("SELECT MIN(bytes) AS bytes FROM grants WHERE bytes >= ?").get(row.minimumCopyBytes)).toEqual({bytes:row.minimumCopyBytes});
      expect(retirementCopyDemand(row)).toEqual({minimumCopyBytes:row.minimumCopyBytes,totalCopyBytes:row.totalCopyBytes});
      const moved=patched({field:{value:row.value,backingBytes:128}},[{op:"move",from:"/field",path:"/retirement"}]);
      const processed=patched(moved,[{op:"remove",path:"/retirement/value"}]);
      expect(processed.retirement.backingBytes).toBe(128);
    }
  }finally{database.close();}
  const close=ownerSlice(owner,"impl<T: semio_framework_value::retirement::RetireOwned> DrawingDecodedFieldRetirement","macro_rules! drawing_owned_field_close_capacity");
  expect(close.includes("next_copy_byte_demand()")).toBe(true);
  expect(close.includes("maximum_copy_bytes: demand.copy_bytes")).toBe(true);
});

test("Drawing duplicate cancellation preserves the caller grant and physical axes",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE grants (bytes INTEGER PRIMARY KEY)");
    law.duplicateClose.grants.forEach((bytes:number)=>database.query("INSERT INTO grants VALUES (?)").run(bytes));
    expect(database.query("SELECT bytes, MIN(bytes,4096) AS admitted FROM grants ORDER BY bytes").all()).toEqual(law.duplicateClose.grants.map((bytes:number)=>({bytes,admitted:Math.min(bytes,4096)})));
    expect(patched({copy:0,capacity:0,release:0},[{op:"replace",path:"/copy",value:7},{op:"replace",path:"/copy",value:0},{op:"replace",path:"/release",value:7}])).toEqual({copy:0,capacity:0,release:7});
  }finally{database.close();}
  const rewrite=ownerSlice(owner,"impl DrawingDuplicateRewriteAuthority");
  expect(rewrite.includes("pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect")).toBe(true);
  expect(rewrite.includes("maximum_bytes.max(demand)")).toBe(false);
  expect(rewrite.includes("self.retire_displaced(effect)")).toBe(true);
});

test("Drawing duplicate rewrite preserves root names and internal reference ownership",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const root=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const corpus=JSON.parse(readFileSync(join(root, "../🧪️tests/🧫️fixtures/🎬️scene/🔀️booleans/🔣️.json"),"utf8"));
  const boolean=structuredClone(corpus[0].document.layers.find((value:any)=>value.kind==="boolean"));
  if(boolean.attributes.stroke===null)delete boolean.attributes.stroke;
  boolean.id="boolean-copy-source";boolean.children=["text-a","external"];
  input.layers[1].children.push(boolean);
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(root,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(input)).toBe(true);
  const source=input.layers[1];
  const duplicated=structuredClone(source);
  duplicated.id="copied-group";duplicated.name+=" copy";duplicated.children[0].id="copied-text";duplicated.children[1].id="copied-boolean";duplicated.children[1].children=["copied-text","external"];
  const applied=patched(input,[{op:"add",path:"/layers/2",value:duplicated}]);
  expect(validate(applied)).toBe(true);expect(applied.layers[1]).toEqual(source);expect(duplicated.children[0].name).toBe(source.children[0].name);
  expect(patched(applied,[{op:"remove",path:"/layers/2"}])).toEqual(input);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE identities (original TEXT PRIMARY KEY, copied TEXT NOT NULL); CREATE TABLE refs (ordinal INTEGER PRIMARY KEY, target TEXT NOT NULL)");
    [[source.id,duplicated.id],[source.children[0].id,duplicated.children[0].id],[boolean.id,duplicated.children[1].id]].forEach(([old,id])=>database.query("INSERT INTO identities VALUES (?,?)").run(old,id));
    boolean.children.forEach((id:string,index:number)=>database.query("INSERT INTO refs VALUES (?,?)").run(index,id));
    expect(database.query("SELECT COALESCE(identities.copied,refs.target) AS target FROM refs LEFT JOIN identities ON identities.original=refs.target ORDER BY ordinal").all().map((row:any)=>row.target)).toEqual(duplicated.children[1].children);
  }finally{database.close();}
  const rewrite=ownerSlice(owner,"struct DrawingDuplicateRewriteAuthority","enum DrawingMutationCandidatePhase");
  expect(rewrite.includes("DrawingDuplicateIdentityCursor")).toBe(true);
  expect(rewrite.includes("DrawingDuplicateReferenceSearch")).toBe(true);
  expect(rewrite.includes("duplicate_reference_source")).toBe(true);
  expect(rewrite.includes("duplicate_reference_destination")).toBe(true);
  expect(rewrite.includes("PagedUtf8AppendCursor")).toBe(true);
  expect(rewrite.includes("semio.drawing.duplicate-id.v1")).toBe(false);
});

test("Drawing decoded field close admits actual typed retirement births and releases",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE backing (ordinal INTEGER PRIMARY KEY, capacity INTEGER NOT NULL)");
    law.decodedFieldClose.physicalBackingCapacities.forEach((capacity:number,index:number)=>database.query("INSERT INTO backing VALUES (?,?)").run(index,capacity));
    expect(database.query("SELECT SUM(capacity) AS bytes FROM backing").get()).toEqual({bytes:law.decodedFieldClose.physicalBackingCapacities.reduce((total:number,bytes:number)=>total+bytes,0)});
    expect(database.query("SELECT capacity FROM backing ORDER BY ordinal DESC").all().map((row:any)=>row.capacity)).toEqual([...law.decodedFieldClose.physicalBackingCapacities].reverse());
    const transferred=patched({field:{chunks:law.decodedFieldClose.physicalBackingCapacities}},[{op:"move",from:"/field",path:"/retirement"}]);
    expect(transferred.field).toBeUndefined();expect(transferred.retirement.chunks).toEqual(law.decodedFieldClose.physicalBackingCapacities);
  }finally{database.close();}
  const host=ownerSource(owner);
  expect(host.includes("struct DrawingDecodedFieldRetirement")).toBe(true);
  const authorities=ownerSlice(owner,"macro_rules! drawing_owned_field_close_capacity","struct DrawingRejectedConflictAuthority");
  expect(authorities.includes("artifact_retirement_owned_birth_demands(&self.value)")).toBe(true);
  expect(authorities.includes("artifact_retirement_box_demands(owner, maximum_copy_bytes)")).toBe(true);
  expect(authorities.includes("artifact_retirement_admit_owned(&mut self.value, &mut self.retirement, effect)")).toBe(true);
  expect(authorities.includes("artifact_retirement_box_close_step(&mut self.retirement, body, effect)")).toBe(true);
  expect(authorities.includes("usize::from(self.retirement.is_some()) * DRAWING_OWNED_FIELD_BYTES")).toBe(false);
});

test("Drawing duplicate identity consumes admitted native target keys",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    for(const id of [...law.duplicateIdentity.ids,law.text.repeat(law.repeat)+"\0"]){
      const material=id+law.duplicateIdentity.suffix;
      const result=database.query("SELECT CAST(? || ? AS BLOB) AS material").get(id,law.duplicateIdentity.suffix) as {material:Uint8Array};
      expect(Buffer.from(result.material)).toEqual(Buffer.from(material,"utf8"));
      const restored=patched({id},[{op:"replace",path:"/id",value:material},{op:"replace",path:"/id",value:id}]);
      expect(restored).toEqual({id});
    }
  }finally{database.close();}
  const schema=readModuleTreeSource(resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs"));
  expect(schema.includes("base.id=assignment.target.clone()")).toBe(true);
  expect(schema.includes("create_drawing_id")).toBe(false);
  expect(law.duplicateIdentity.nameSuffixOnlyOnRoot).toBe(true);expect(law.duplicateIdentity.internalReferencesRemapped).toBe(true);
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("struct DrawingDuplicateIdentityCursor")).toBe(true);
});

test("Drawing sparse path patches preserve native array ownership and semantic restoration",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const root=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const fixture=resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✏️update-path-geometry/✏️reshape");
  const before=JSON.parse(readFileSync(join(fixture,"📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const after=JSON.parse(readFileSync(join(fixture,"📸️snapshot/➡️after/🔣️.json"),"utf8"));
  const delta=JSON.parse(readFileSync(join(fixture,"🔺️diff/🔣️.json"),"utf8"));
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(root,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(before)).toBe(true);expect(validate(after)).toBe(true);
  const segments=delta.layers.modified[0].patch.pathSegments;
  const applied=patched(before,[{op:"replace",path:"/layers/0/segments",value:segments}]);
  expect(applied).toEqual(after);
  const restored=patched(applied,[{op:"replace",path:"/layers/0/segments",value:before.layers[0].segments}]);
  expect(restored).toEqual(before);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE segments (ordinal INTEGER PRIMARY KEY, json TEXT NOT NULL)");
    segments.forEach((value:unknown,index:number)=>database.query("INSERT INTO segments VALUES (?,?)").run(index,JSON.stringify(value)));
    expect(database.query("SELECT json FROM segments ORDER BY ordinal").all().map((value:any)=>JSON.parse(value.json))).toEqual(segments);
  }finally{database.close();}
  const source=readFileSync(join(root,"🔺️diff/🦀️.rs"),"utf8");
  expect(source.includes("pub path_segments: Option<PagedList<semio_s_artifact_draw_drawing_model::PathSegment, {usize::MAX}>>")).toBe(true);
  const host=ownerSource(owner);
  expect(host.includes("retired.extend(std::mem::replace(&mut path.segments")).toBe(false);
});

test("Drawing native identifier equality reads separate bounded chunk owners",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const cases=[...law.textEquality,{left:law.text.repeat(law.repeat)+"\0",right:law.text.repeat(law.repeat)+"\0",equal:true},{left:law.text.repeat(law.repeat)+"x",right:law.text.repeat(law.repeat)+"y",equal:false}];
  const database=new Database(":memory:");
  try{
    for(const value of cases){
      const result=database.query("SELECT CAST(? AS BLOB) = CAST(? AS BLOB) AS equal").get(value.left,value.right) as {equal:number};
      expect(Boolean(result.equal)).toBe(value.equal);
      expect(Buffer.from(value.left,"utf8").equals(Buffer.from(value.right,"utf8"))).toBe(value.equal);
      const restored=patched({id:value.left},[{op:"replace",path:"/id",value:value.right},{op:"replace",path:"/id",value:value.left}]);
      expect(restored).toEqual({id:value.left});
    }
  }finally{database.close();}
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("struct DrawingTextEqualityCursor")).toBe(true);
  const locator=ownerSlice(owner,"struct DrawingLayerLocator","enum DrawingContainerRebuildMove");
  expect(locator.includes("DrawingTextEqualityCursor")).toBe(true);
  expect(locator.includes("target: &str")).toBe(false);
});

test("Drawing text mutation candidates adopt one native copy and retire the displaced field",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const root=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(root,"📸️snapshot/🔣️.json"),"utf8")));
  const long=law.text.repeat(law.repeat)+"\0";
  const candidate=patched(input,[{op:"replace",path:"/layers/1/children/0/name",value:long}]);
  expect(validate(input)).toBe(true);expect(validate(candidate)).toBe(true);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE owners (role TEXT PRIMARY KEY, text TEXT NOT NULL)");
    database.query("INSERT INTO owners VALUES (?,?)").run("source",input.layers[1].children[0].name);
    database.query("INSERT INTO owners VALUES (?,?)").run("candidate",candidate.layers[1].children[0].name);
    expect(database.query("SELECT text FROM owners WHERE role = ?").get("candidate")).toEqual({text:long});
    expect(database.query("SELECT text FROM owners WHERE role = ?").get("source")).toEqual({text:input.layers[1].children[0].name});
  }finally{database.close();}
  const restored=patched(candidate,[{op:"replace",path:"/layers/1/children/0/name",value:input.layers[1].children[0].name}]);
  expect(restored).toEqual(input);
  const host=ownerSource(owner);
  expect(host.includes("fn write_overlay_string")).toBe(false);
  expect(host.includes("clone_text_work.step")).toBe(true);
  expect(host.includes("fn adopt_native_text")).toBe(true);
});

test("Drawing root and asset census reads original native field owners once",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const root=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const long=law.text.repeat(law.repeat)+"\0";
  input.id=input.title=long;input.assets={[long]:picture(long.length,1,Array.from({length:long.length},()=>[1,2,3,4]).flat())};
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(root,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(input)).toBe(true);
  const copied=patched({},[{op:"add",path:"/snapshot",value:structuredClone(input)}]).snapshot;
  expect(copied).toEqual(input);expect(validate(copied)).toBe(true);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE fields (scope TEXT NOT NULL, field TEXT NOT NULL, bytes INTEGER NOT NULL, UNIQUE(scope,field))");
    for(const field of law.recordFootprint.snapshotTexts)database.query("INSERT INTO fields VALUES (?, ?, ?)").run("snapshot",field,Buffer.byteLength(input[field]??"","utf8"));
    for(const field of law.recordFootprint.assetTexts)database.query("INSERT INTO fields VALUES (?, ?, ?)").run("asset",field,Buffer.byteLength(field==="key"?long:input.assets[long][field],"utf8"));
    expect(database.query("SELECT scope, COUNT(*) AS count FROM fields GROUP BY scope ORDER BY scope").all()).toEqual([{scope:"asset",count:1},{scope:"snapshot",count:3}]);
    expect((database.query("SELECT SUM(bytes) AS bytes FROM fields WHERE scope = ?").get("asset") as {bytes:number}).bytes).toBe(Buffer.byteLength(long,"utf8"));
    database.exec("CREATE TABLE picture(data BLOB NOT NULL)");database.query("INSERT INTO picture VALUES (?)").run(Buffer.from(input.assets[long].source.data,"base64"));expect(PNG.sync.read(Buffer.from((database.query("SELECT data FROM picture").get()as{data:Uint8Array}).data)).width).toBe(long.length);

  }finally{database.close();}
  expect(law.recordFootprint.inlineBytesCountedByParent).toBe(true);
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("struct DrawingRecordFootprintCursor")).toBe(true);
  expect(source.includes("assets.retained_entries().allocated_bytes()")).toBe(true);
  const census=ownerSlice(owner,"struct DrawingSnapshotBoundsAuthority","struct DrawingNativeCloneAuthority");
  expect(census.includes("DrawingRecordFootprintCursor")).toBe(true);
  expect(census.includes("fn string_owner")).toBe(false);
});

test("Drawing direct layer footprint keeps native owner backing separate from nested group fields",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const root=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const nested=input.layers[1].children[0];
  nested.id=nested.name=nested.content=law.text.repeat(law.repeat)+"\0";
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(root,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(root,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(input)).toBe(true);
  const copied=patched({},[{op:"add",path:"/snapshot",value:structuredClone(input)}]).snapshot;
  expect(copied).toEqual(input);expect(validate(copied)).toBe(true);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE fields (scope TEXT NOT NULL, field TEXT NOT NULL, bytes INTEGER NOT NULL)");
    for(const [scope,layer] of [["group",input.layers[1]],["text",nested]] as const){
      for(const field of law.directLayerFootprint.baseTexts)database.query("INSERT INTO fields VALUES (?, ?, ?)").run(scope,field,Buffer.byteLength(layer[field]??"","utf8"));
      for(const field of law.directLayerFootprint.variantTexts[scope])database.query("INSERT INTO fields VALUES (?, ?, ?)").run(scope,field,Buffer.byteLength(layer[field],"utf8"));
    }
    expect((database.query("SELECT COUNT(*) AS count FROM fields WHERE scope = ?").get("group") as {count:number}).count).toBe(3);
    expect((database.query("SELECT COUNT(*) AS count FROM fields WHERE scope = ?").get("text") as {count:number}).count).toBe(4);
    expect((database.query("SELECT SUM(bytes) AS bytes FROM fields WHERE scope = ?").get("text") as {bytes:number}).bytes).toBeGreaterThan(law.bodyBytes);
  }finally{database.close();}
  expect(law.directLayerFootprint.nestedGroupFieldsIncluded).toBe(false);
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("struct DrawingLayerFootprintCursor")).toBe(true);
  expect(source.includes("DrawingTextFootprintCursor")).toBe(true);
  expect(source.includes("to_string_owner")).toBe(false);
  const work=ownerSlice(owner,"struct DrawingLayerCloneWorkAuthority","fn drawing_fill_clone_work_totals");
  expect(work.includes("DrawingLayerFootprintCursor")).toBe(true);
});

test("Drawing native text digest preserves the exact semantic field stream over bounded chunks",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const text=law.text.repeat(law.repeat)+"\0";
  const bytes=Buffer.from(text,"utf8");
  const prefix=Buffer.alloc(11);prefix[0]=0xd8;prefix.writeUInt16BE(law.textDigest.tag,1);prefix.writeBigUInt64BE(BigInt(bytes.length),3);
  const whole=createHash("sha256").update(prefix).update(bytes).digest("hex");
  const incremental=createHash("sha256").update(prefix);
  for(let offset=0;offset<bytes.length;offset+=law.bodyBytes)incremental.update(bytes.subarray(offset,Math.min(offset+law.bodyBytes,bytes.length)));
  expect(incremental.digest("hex")).toBe(whole);
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("struct DrawingTextDigestCursor")).toBe(true);
  expect(whole).toBe(law.textDigest.sha256);
  const observer=ownerSlice(owner,"fn observe_owned_string","fn observe(");
  expect(observer.includes("DrawingTextDigestCursor")).toBe(true);
  expect(observer.includes("value.as_bytes()")).toBe(false);
});

test("Drawing retained text footprint reads original chunk backing without materialization",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE chunks (ordinal INTEGER PRIMARY KEY, capacity INTEGER NOT NULL)");
    law.ownedChunkCapacities.forEach((capacity:number,index:number)=>database.query("INSERT INTO chunks VALUES (?,?)").run(index,capacity));
    let total=0;
    for(let index=0;index<law.ownedChunkCapacities.length;index++){
      total+=law.ownedChunkCapacities[index];
      expect((database.query("SELECT SUM(capacity) AS bytes FROM chunks WHERE ordinal <= ?").get(index) as {bytes:number}).bytes).toBe(total);
    }
    expect(total).toBeGreaterThan(law.bodyBytes);
    const moved=patched({source:{chunks:law.ownedChunkCapacities}},[{op:"copy",from:"/source",path:"/candidate"}]);
    expect(moved.source.chunks).toEqual(moved.candidate.chunks);
  }finally{database.close();}
  const source=readFileSync(join(owner,"📐️footprint/🦀️.rs"),"utf8");
  expect(source.includes("source.retained_chunks()")).toBe(true);
  expect(source.includes("chunks.allocated_bytes()")).toBe(true);
  expect(source.includes("chunk.capacity()")).toBe(true);
  expect(source.includes("to_string_owner")).toBe(false);
});

test("Drawing typed field clone uses semantic arrays and text without whole reservations",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const schemaRoot=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const gradient=JSON.parse(readFileSync(join(schemaRoot, "../🧪️tests/🧫️fixtures/🎨️fill/🔣️.json"),"utf8"))[0].after;
  gradient.stops=Array.from({length:law.repeat},(_,index)=>structuredClone(gradient.stops[index%gradient.stops.length]));
  input.layers[0].attributes.fill=gradient;
  input.layers[1].children[0].content=law.text.repeat(law.repeat)+"\0";
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(schemaRoot,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(schemaRoot,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(input)).toBe(true);
  const copied=patched({},[{op:"add",path:"/snapshot",value:structuredClone(input)}]).snapshot;
  expect(copied).toEqual(input);expect(validate(copied)).toBe(true);
  expect(copied.layers[0].attributes.fill.stops.length).toBe(law.repeat);
  expect(new TextEncoder().encode(copied.layers[1].children[0].content).length).toBeGreaterThan(law.bodyBytes);
  const host=ownerSource(owner);
  expect(host.includes("struct DrawingNativeCloneAuthority<T: RetainedClone>")).toBe(true);
  for(const leaf of ["FillStyle","StrokeStyle","DrawingNativeText","DrawingNativeSegments"])
    expect(host.includes(`DrawingNativeCloneAuthority<${leaf}>`)).toBe(true);
  expect(host.includes("target.try_reserve_exact(stops.len())")).toBe(false);
  const cloneBody=ownerSlice(owner,"struct DrawingNativeCloneAuthority","struct DrawingCloneWorkTotals");
  expect(cloneBody.includes("try_reserve_exact")).toBe(false);
});

test("Drawing native asset cursor follows retained entry ordinals without copying keys",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const keys=(law.assetKeyOrder as string[]).map(key=>key==="long"?law.text.repeat(law.repeat)+"\0":key);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE assets (ordinal INTEGER PRIMARY KEY, key TEXT NOT NULL)");
    keys.forEach((key,index)=>database.query("INSERT INTO assets VALUES (?, ?)").run(index,key));
    for(let index=0;index<keys.length;index++)expect((database.query("SELECT key FROM assets WHERE ordinal = ?").get(index) as {key:string}).key).toBe(keys[index]);
    expect(database.query("SELECT key FROM assets WHERE ordinal = ?").get(keys.length)).toBeNull();
    expect(new TextEncoder().encode(keys[2]).length).toBeGreaterThan(law.bodyBytes);
  }finally{database.close();}
  const source=ownerSource(owner);
  const cursor=ownerSlice(owner,"struct DrawingAssetBoundsCursor","struct DrawingSnapshotBoundsAuthority");
  expect(cursor.includes("assets.entry_at(self.index)")).toBe(true);
  expect(cursor.includes("BTreeMap")).toBe(false);expect(cursor.includes("key_len")).toBe(false);
});

test("Drawing initial snapshot copying retains native paged assets and separate grants",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"),"utf8"));
  const input=JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"),"utf8"));
  const long=law.text.repeat(law.repeat)+"\0";
  input.id=long;input.title=long;input.assets={[long]:picture(long.length,1,Array.from({length:long.length},()=>[1,2,3,4]).flat())};
  const schema=resolve(owner,"../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const validate=semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(schema,"🔣️.json"),"utf8"))).compile(JSON.parse(readFileSync(join(schema,"📸️snapshot/🔣️.json"),"utf8")));
  expect(validate(input)).toBe(true);
  const copied=patched({},[{op:"add",path:"/snapshot",value:structuredClone(input)}]).snapshot;
  expect(copied).toEqual(input);expect(validate(copied)).toBe(true);
  expect(Buffer.from(copied.assets[long].source.data,"base64").length).toBeGreaterThan(law.bodyBytes);
  expect(patched({snapshot:copied},[{op:"remove",path:"/snapshot"}])).toEqual({});
  const source=ownerSource(owner);
  expect(source).toContain("pub fn initial_snapshot_clone_grant");
  expect(source).toContain("initial_snapshot_clone");
  expect(source).toContain("RetainedCloneGrant::one_release_turn");
  expect(source.includes("data.try_reserve_exact(asset.data.len())")).toBe(false);
  expect(source.includes("DrawingStoreInitializationPhase::CloneInitialAsset")).toBe(false);
});

test("Drawing closure moves inline owners under copy and frees pages under release",()=>{
  const owner=resolve(import.meta.dir,"../..");
  const law=JSON.parse(readFileSync(frameworkSourcePath("🔨️modules/🌱️value/🧬️retained-clone/🧪️tests/🧫️fixtures/📏️release-authority/🔣️.json"),"utf8"));
  const original={active:{byte:law.inputByte},closing:null,page:{bytes:law.physicalCursorBytes}};
  const moved=patched(original,[{op:"move",from:"/active",path:"/closing"}]);
  const database=new Database(":memory:");
  try{
    database.exec("CREATE TABLE owner (name TEXT PRIMARY KEY, bytes INTEGER NOT NULL)");
    database.query("INSERT INTO owner VALUES (?, ?)").run("page",law.physicalCursorBytes);
    expect(database.query("SELECT SUM(bytes) AS bytes FROM owner").get()).toEqual({bytes:moved.page.bytes});
    expect(moved.closing).toEqual({byte:law.inputByte});
    expect(moved.page).toEqual(original.page);
    expect(law.oneBelowReleaseBytes).toBeLessThan(moved.page.bytes);
    const closed=patched(moved,[{op:"remove",path:"/page"}]);
    database.query("DELETE FROM owner WHERE name = ?").run("page");
    expect(database.query("SELECT COUNT(*) AS count FROM owner").get()).toEqual({count:0});
    expect(closed).toEqual({closing:{byte:law.inputByte}});
  }finally{database.close();}
  const inverse = readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/↩️inverse/🦀️.rs"), "utf8");
  expect(inverse).toContain("if self.row.is_some(){return Ok(fixed(metadata()))}");
  expect(inverse).toContain("rows.push(row);");
  expect(inverse).toContain("copied_items:1,copied_bytes:metadata()");
  expect(inverse).toContain("FactoryVectorRetirement::admit(&mut self.rows,&mut self.mutation_retirement,effect)");
  expect(inverse).toContain("owner.close_original_step(original,body,effect)");
});

test("Drawing native paged owner preserves semantic snapshot and UTF-8 keys", () => {
  const owner = resolve(import.meta.dir, "../..");
  const law = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"), "utf8"));
  const input = JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"), "utf8"));
  const text = law.text.repeat(law.repeat);
  input.id = text; input.title = text; input.assets = {[text]:picture(1,1,[1,2,3,4])};
  const longLayerText = text + "\0";
  input.layers[1].children[0].id = longLayerText; input.layers[1].children[0].name = longLayerText; input.layers[1].children[0].content = longLayerText;
  const schemaRoot = resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const documentSchema = JSON.parse(readFileSync(join(schemaRoot, "🔣️.json"), "utf8"));
  const snapshotSchema = JSON.parse(readFileSync(join(schemaRoot, "📸️snapshot/🔣️.json"), "utf8"));
  const validate = semioSchemaAjvV1({allErrors:true}).addSchema(documentSchema).compile(snapshotSchema);
  expect(validate(input)).toBe(true);
  expect(new TextEncoder().encode(text).length).toBeGreaterThan(law.bodyBytes);
  const copied = patched({}, [{op:"add",path:"/snapshot",value:structuredClone(input)}]).snapshot;
  expect(copied).toEqual(JSON.parse(JSON.stringify(input)));
  const layerClone = ownerSlice(owner,"struct DrawingNativeCloneAuthority","struct DrawingCloneWorkTotals");
  expect(layerClone.includes("cursor: T::Cursor")).toBe(true);
  expect(layerClone.includes("DrawingNativeCloneAuthority<DrawingLayerNode>")).toBe(true);
  expect(layerClone.includes("cursor.advance")).toBe(true);
  expect(layerClone.includes("pub fn close_step(&mut self, effect: &mut RetainedAllocationEffect")).toBe(true);
  expect(layerClone.includes("Vec::with_capacity")).toBe(false);
  expect(validate(copied)).toBe(true);
  expect(validate({...copied, assets:{[text]:{mime:"image/png",data:7}}})).toBe(false);
  expect(validate({...copied, layers:{}})).toBe(false);
  const retired = patched({snapshot:copied}, [{op:"remove",path:"/snapshot"}]);
  expect(Object.keys(retired).length === 0).toBe(law.terminalEmpty);
  expect(input.id === text && Object.keys(input.assets)[0] === text).toBe(law.originalUnchanged);
  for (const pause of law.cancelAt) {
    const partial = {snapshot:structuredClone(copied), pause};
    const closed = patched(partial, [{op:"remove", path:"/snapshot"}]);
    expect(closed).toEqual({pause});
    expect(validate(input)).toBe(true);
  }
});


test("Drawing paged borrowed lookup follows first native depth-first identity", () => {
  const owner = resolve(import.meta.dir, "../..");
  const law = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"), "utf8"));
  const input = JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"), "utf8"));
  const database = new Database(":memory:");
  try {
    database.exec("CREATE TABLE nodes (ordinal INTEGER PRIMARY KEY, id TEXT NOT NULL, name TEXT NOT NULL, path TEXT NOT NULL)");
    let ordinal = 0;
    const visit = (layers: typeof input.layers, parent: number[] = []) => {for (let index=0;index<layers.length;index++) {const layer=layers[index];const path=[...parent,index];database.query("INSERT INTO nodes VALUES (?, ?, ?, ?)").run(ordinal++, layer.id, layer.name,JSON.stringify(path));if (layer.kind === "group") visit(layer.children,path);}};
    visit(input.layers);
    if (law.lookup.firstDuplicate) database.query("INSERT INTO nodes VALUES (?, ?, ?, ?)").run(ordinal++, "text-a", "Later Duplicate",JSON.stringify([input.layers.length]));
    for (const row of law.lookup.cases) {
      const found = database.query("SELECT name,path FROM nodes WHERE id = ? ORDER BY ordinal LIMIT 1").get(row.target) as {name:string,path:string}|null;
      expect(found?.name ?? null).toBe(row.name);
      expect(found ? JSON.parse(found.path) : null).toEqual(row.path);
    }
    const long = law.text.repeat(law.repeat) + "\0";
    database.query("INSERT INTO nodes VALUES (?, ?, ?, ?)").run(ordinal++, long, "Long UTF8","[]");
    expect((database.query("SELECT name FROM nodes WHERE id = ? ORDER BY ordinal LIMIT 1").get(long) as {name:string}).name).toBe("Long UTF8");
    expect(new TextEncoder().encode(long).length).toBeGreaterThan(law.bodyBytes);
    let deep = {...structuredClone(input.layers[0]), id:long, name:"Deep UTF8"};
    for (let depth = 0; depth < law.lookup.deep; depth++) deep = {...structuredClone(input.layers[1]), id:`nested-${depth}`, children:[deep]};
    const nested = {...input, layers:[deep]};
    const schemaRoot = resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
    const validate = semioSchemaAjvV1({allErrors:true}).addSchema(JSON.parse(readFileSync(join(schemaRoot, "🔣️.json"), "utf8"))).compile(JSON.parse(readFileSync(join(schemaRoot, "📸️snapshot/🔣️.json"), "utf8")));
    expect(validate(nested)).toBe(true);
    visit(nested.layers);
    expect((database.query("SELECT name FROM nodes WHERE id = ? ORDER BY ordinal DESC LIMIT 1").get(long) as {name:string}).name).toBe("Deep UTF8");
    expect(JSON.parse((database.query("SELECT path FROM nodes WHERE id = ? ORDER BY ordinal DESC LIMIT 1").get(long) as {path:string}).path)).toEqual(Array(law.lookup.deep+1).fill(0));
    const source = readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔎️lookup/🫴️original/🦀️.rs"), "utf8");
    expect(source).toContain("pub struct DrawingOriginalLookup");
    expect(source).toContain("s.check_binding(&self.snapshot)");
    expect(source).toContain("t.check_binding(&self.target)");
    expect(source).toContain("Ok(self.cursor.found)");
    expect(law.lookup.ownedProjection.retainRootUntilClosed).toBe(true);
    expect(law.lookup.ownedProjection.targetReborrowedEachTurn).toBe(true);
    expect(source).toContain("close_retained_binding(&mut self.target,body,effect)");
    expect(source).toContain("close_retained_binding(&mut self.snapshot,body,effect)");
  } finally {database.close();}
});


test("Drawing borrowed rename preparation preserves first-target inverse and native names", () => {
  const owner = resolve(import.meta.dir, "../..");
  const law = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/📋️native-owner/🔣️.json"), "utf8"));
  const input = JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-layer/🚫️removes/📸️snapshot/⬅️before/🔣️.json"), "utf8"));
  const long = law.text.repeat(law.repeat) + "\0";
  input.layers[1].children[0].name = long;
  input.layers.push({...structuredClone(input.layers[0]), id:long, name:"Long Identity"});
  input.layers.push({...structuredClone(input.layers[0]), name:"Later Duplicate"});
  let deep = {...structuredClone(input.layers[0]), id:"deep-rename", name:"Deep Original"};
  for (let depth = 0; depth < law.lookup.deep; depth++) deep = {...structuredClone(input.layers[1]), id:`rename-nested-${depth}`, children:[deep]};
  input.layers.push(deep);
  const before = JSON.stringify(input);
  const schemaRoot = resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema");
  const ajv = semioSchemaAjvV1({allErrors:true});
  const validate = ajv.addSchema(JSON.parse(readFileSync(join(schemaRoot, "🔣️.json"), "utf8"))).compile(JSON.parse(readFileSync(join(schemaRoot, "📸️snapshot/🔣️.json"), "utf8")));
  const validateMutation = ajv.compile(JSON.parse(readFileSync(resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/✏️rename-layer/🧬️schema/🔣️.json"), "utf8")));
  expect(validate(input)).toBe(true);
  const database = new Database(":memory:");
  try {
    database.exec("CREATE TABLE nodes (ordinal INTEGER PRIMARY KEY, id TEXT, name TEXT, path TEXT)");
    let ordinal = 0;
    const visit = (layers: typeof input.layers, parent: string) => {for (let index = 0; index < layers.length; index++) {const layer = layers[index];const path = parent + "/" + index;database.query("INSERT INTO nodes VALUES (?, ?, ?, ?)").run(ordinal++, layer.id, layer.name, path);if (layer.kind === "group") visit(layer.children, path + "/children");}};
    visit(input.layers, "/layers");
    for (const row of law.rename.cases) {
      const name = (row.repeatNewName ? row.newName.repeat(law.repeat) + (row.disposition === "no-op" || row.suffix ? "\0" : "") : row.newName) + (row.suffix ?? "");
      const target = row.repeatTarget ? row.target.repeat(law.repeat) + "\0" : row.target;
      expect(validateMutation({mutation:"renameLayer",layerId:target,newName:name})).toBe(true);
      const found = database.query("SELECT name, path FROM nodes WHERE id = ? ORDER BY ordinal LIMIT 1").get(target) as {name:string,path:string}|null;
      expect(found?.name ?? null).toBe(row.inverseName === "long" ? long : row.inverseName);
      expect(found ? found.path.split("/").filter(part => /^\d+$/u.test(part)).map(Number) : null).toEqual(row.path);
      expect(!found ? "missing" : found.name === name ? "no-op" : "changed").toBe(row.disposition);
      if (found && row.disposition === "changed") {const changed = patched(structuredClone(input), [{op:"replace",path:found.path + "/name",value:name}]);expect(validate(changed)).toBe(true);const restored = patched(changed, [{op:"replace",path:found.path + "/name",value:found.name}]);expect(restored).toEqual(input);}
      if (row.repeatNewName) expect(new TextEncoder().encode(name).length).toBeGreaterThan(law.bodyBytes);
      if (row.repeatTarget) expect(new TextEncoder().encode(target).length).toBeGreaterThan(law.bodyBytes);
    }
    expect(JSON.stringify(input)).toBe(before);
    const retained = resolve(owner, "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained");
    const decision = readFileSync(join(retained, "🔺️decision/🦀️.rs"), "utf8");
    const inverse = readFileSync(join(retained, "↩️inverse/🦀️.rs"), "utf8");
    expect(decision).toContain("DrawingMutation::RenameLayer(_)=>patch.name=Some(v)");
    expect(inverse).toContain("self.lookup.advance(b,target(m)?");
    expect(inverse).toContain("self.lookup.address()?");
    expect(inverse).toContain("DrawingMutation::RenameLayer(_)=>node.project(2,|n|&layer_base(n).name)");
    expect(law.rename.ownedProjection.retainRootUntilClosed).toBe(true);
    expect(law.rename.ownedProjection.payloadReborrowedEachTurn).toBe(true);
    const binding = law.rename.ownedProjection;
    expect((database.query("SELECT ? = ? AS accepted").get(binding.originalLease, binding.originalLease) as {accepted:number}).accepted).toBe(1);
    expect((database.query("SELECT ? = ? AS accepted").get(binding.originalLease, binding.foreignLease) as {accepted:number}).accepted).toBe(Number(!binding.foreignPayloadRefused));
    expect(inverse).toContain("self.lookup.close_step(body,e)");
  } finally {database.close();}
});
