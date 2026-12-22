import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import TOML from "@iarna/toml";
import {join} from "node:path";
import {componentPassPlanV1} from "../../../../../⚡️caching/🦀️cargo/🟦️.ts";
import {planCargoProfilePolicyV1,renderCargoProfileConfigurationV1,selectedCargoProfileCompositionsV1,usesLeanCargoComponentProfileV1} from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
import localCases from "./🔣️prototype-local.json" with {type:"json"};

const protocol=schema.definitions.PolicyProtocol.const,owner={kind:"repository",owner:fixture.owner} as const;
const known=[...fixture.first,...fixture.regular,...fixture.others,...fixture.unlisted,...fixture.future,...fixture.isolated];
const request=(mode:string,compositions:string[])=>({version:1,mode,target:fixture.target,producer:fixture.producer,operation:fixture.operation,compositions});

test("CAD extension prototype finals use the same lean policy as release",()=>{
 const db=new Database(":memory:");try{for(const name of fixture.prototypeLeanCad){const oracle=db.query("select 'off' as lto").get() as {lto:string};for(const mode of ["prototype","release"])expect(planCargoProfilePolicyV1(request(mode,[name]),owner).target.lto,name+" "+mode).toBe(oracle.lto);}}finally{db.close();}
});

test("Flow extension prototypes select lean without changing other components",()=>{
 const db=new Database(":memory:");try{
  const root=import.meta.dir,names=[...fixture.prototypeLeanFlow,fixture.prototypeThin[0]!],manifest=join(root,"flow","Cargo.toml"),workspace={manifest,packages:names,manifests:Object.fromEntries(names.map(name=>[name,join(root,"flow",name,"Cargo.toml")])),pluginIds:Object.fromEntries(names.map(name=>[name,name]))};
  for(const name of names){const lean=Boolean((db.query("select ?1 like 'semio-s-plugin-flow-%' as lean").get(name) as {lean:number}).lean),{plan,selectors}=renderCargoProfileConfigurationV1(request("prototype",[name]),fixture.owner,"repository");expect(plan.target.lto,name).toBe(lean?fixture.lean.lto:fixture.thin.lto);expect((TOML.parse(selectors.join("\n")) as {profile:{prototype:{lto:string}}}).profile.prototype.lto,name).toBe(lean?fixture.lean.lto:fixture.thin.lto);}
  const passes=componentPassPlanV1(root,new Set(names),"prototype",[workspace]).passes;expect(passes.find(pass=>pass.id.endsWith("-lean"))?.packages.map(row=>row.name).sort()).toEqual([...fixture.prototypeLeanFlow].sort());expect(passes.find(pass=>!pass.id.endsWith("-lean"))?.packages.map(row=>row.name)).toEqual([fixture.prototypeThin[0]!]);
 }finally{db.close();}
});

test("WFC prototype links lean and strips symbols before publishing",()=>{
 const selection=request("prototype",[fixture.wfcPrototypeComponent]);
 const {plan,selectors}=renderCargoProfileConfigurationV1(selection,fixture.owner,"repository");
 expect(plan.target).toEqual(protocol.settings["component-lean"]);
 expect(TOML.parse(selectors.join("\n"))).toMatchObject({profile:{prototype:{lto:fixture.lean.lto,strip:"symbols","opt-level":fixture.lean.optLevel,"codegen-units":fixture.lean.codegenUnits,debug:fixture.lean.debug,incremental:false}}});
});

test("Shooting alone links lean in prototype while mixed thin selections remain thin",()=>{
 const name=fixture.shootingPrototypeComponent,db=new Database(":memory:");
 try{
  const expected=db.query("select 'off' as alone, 'thin' as mixed").get() as {alone:string;mixed:string};
  const alone=renderCargoProfileConfigurationV1(request("prototype",[name]),fixture.owner,"repository");
  expect(alone.plan.target.lto).toBe(expected.alone);
  expect(TOML.parse(alone.selectors.join("\n"))).toMatchObject({profile:{prototype:{lto:expected.alone}}});
  expect(planCargoProfilePolicyV1(request("prototype",[name,fixture.prototypeThin[0]!]),owner).target.lto).toBe(expected.mixed);
 }finally{db.close();}
});

/** 🧷️ Release WASI components link lean by default; only a listed thin opt-out with a reason keeps ThinLTO, so a new component never stays thin silently. */
test("the release default is lean and every thin opt-out names a unique package with a reason",()=>{
 const links=protocol.componentLinks;
 expect<unknown>(links.release.default).toBe("lean");
 expect<unknown>(links.prototype.default).toBe("thin");
 expect<unknown>(Object.keys(protocol)).not.toContain("leanCompositions");
 const thin=links.release.thin as readonly {package:string;reason:string}[];
 expect<unknown>(new Set(thin.map(row=>row.package)).size).toBe(thin.length);
 for(const row of thin){expect<unknown>(row.package.length).toBeGreaterThan(0);expect<unknown>(row.reason.trim().length,row.package).toBeGreaterThan(0);}
});

test("every known and future release component selects the lean row alone and together, unless it is a listed thin opt-out",()=>{
 const settings=protocol.settings,optOut=new Set((protocol.componentLinks.release.thin as readonly {package:string}[]).map(row=>row.package));
 for(const name of known){
  const lean=!optOut.has(name),plan=planCargoProfilePolicyV1(request("release",[name]),owner);
  expect<unknown>(plan.target.lto,name).toBe(lean?fixture.lean.lto:fixture.thin.lto);
  expect<unknown>(usesLeanCargoComponentProfileV1("release",name),name).toBe(lean);
  if(lean){expect<unknown>(plan.target).toEqual(settings["component-lean"]);expect<unknown>(plan.target.optLevel).toBe(fixture.lean.optLevel);expect<unknown>(plan.target.codegenUnits).toBe(fixture.lean.codegenUnits);expect<unknown>(plan.target.debug).toBe(fixture.lean.debug);}
 }
 const all=planCargoProfilePolicyV1(request("release",known),owner).target.lto;
 expect<unknown>(all).toBe(optOut.size?fixture.thin.lto:fixture.lean.lto);
 const {selectors}=renderCargoProfileConfigurationV1(request("release",fixture.regular),fixture.owner,"repository");
 expect<unknown>(TOML.parse(selectors.join("\n"))).toMatchObject({profile:{release:{lto:fixture.lean.lto,"opt-level":fixture.lean.optLevel,"codegen-units":fixture.lean.codegenUnits,debug:fixture.lean.debug}}});
});

test("the prototype default stays thin: roots without a prototype opt-in keep thin, and an oracle agrees with the planner",()=>{
 const db=new Database(":memory:");
 try{
  db.run("create table prototype(name text primary key)");
  for(const name of protocol.componentLinks.prototype.lean)db.query("insert into prototype values (?)").run(name);
  for(const name of fixture.prototypeThin){
   expect<unknown>(db.query("select 1 from prototype where name = ?").get(name),name).toBeNull();
   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(fixture.thin.lto);
  }
  for(const name of known){
   const oracle=db.query("select case when ?1=?2 then 'local' when exists(select 1 from prototype where name = ?1) then 'off' else 'thin' end lto").get(name,localCases.package) as {lto:string};
   expect<unknown>(planCargoProfilePolicyV1(request("prototype",[name]),owner).target.lto,name).toBe(oracle.lto==="local"?false:oracle.lto);
  }
 }finally{db.close();}
});

test("a selection-free release build keeps its thin row, and the release plan folds every Hub root into one lean pass",()=>{
 expect<unknown>(planCargoProfilePolicyV1({version:1,mode:"release",target:fixture.target,producer:fixture.producer,operation:fixture.operation},owner).target.lto).toBe(fixture.thin.lto);
 const root=import.meta.dir,names=[...fixture.first,...fixture.regular,...fixture.others,...fixture.unlisted,fixture.future[0]!],manifest=join(root,"hub","Cargo.toml");
 const workspace={manifest,packages:names,manifests:Object.fromEntries(names.map(name=>[name,join(root,"hub",name,"Cargo.toml")])),pluginIds:Object.fromEntries(names.map(name=>[name,name]))};
 const {passes}=componentPassPlanV1(root,new Set(names),"release",[workspace]);
 expect<unknown>(passes.map(pass=>pass.id)).toEqual(["release-00-lean"]);
 expect<unknown>(passes[0]!.packages.map(row=>row.name).sort()).toEqual([...names].sort());
 expect<unknown>(planCargoProfilePolicyV1(request("release",names),owner).target.lto).toBe(fixture.lean.lto);
});


test("prototype local LTO selects only the exact Remodel component and splits mixed passes",()=>{
 const db=new Database(":memory:");try{
  for(const row of localCases.cases){
   const selected=selectedCargoProfileCompositionsV1(row.args),oracle=db.query("select case when json_array_length(?1)=1 and json_extract(?1,\'$[0]\')=?2 then 1 else 0 end local").get(JSON.stringify(selected??[]),localCases.package) as {local:number};
   expect(selected??null,row.name).toEqual(row.selected);
   expect(row.lto,row.name).toBe(oracle.local?false:"thin");
   for(const producer of ["artifact","wasm-component"]){const input={version:1,mode:"prototype",target:fixture.target,producer,operation:"build",...(selected?{compositions:selected}:{})},rendered=renderCargoProfileConfigurationV1(input,fixture.owner,"repository"),document=rendered.selectors.join("\n");expect(rendered.plan.target.lto,row.name).toBe(row.lto);expect(TOML.parse(document)).toEqual(Bun.TOML.parse(document));expect((TOML.parse(document) as {profile:{prototype:{lto:unknown}}}).profile.prototype.lto).toBe(row.lto);}
  }
  const names=[localCases.package,localCases.other],root=import.meta.dir,manifest=join(root,"hub","Cargo.toml"),workspace={manifest,packages:names,manifests:Object.fromEntries(names.map(name=>[name,join(root,"hub",name,"Cargo.toml")])),pluginIds:Object.fromEntries(names.map(name=>[name,name]))};
  const {passes}=componentPassPlanV1(root,undefined,"prototype",[workspace],[{workspace:"hub/Cargo.toml",mode:"prototype",lean:false,members:names}]);
  expect(passes.map(pass=>pass.packages.map(row=>row.name)).sort()).toEqual(names.map(name=>[name]).sort());
  for(const pass of passes){const selected=pass.packages.map(row=>row.name),plan=planCargoProfilePolicyV1(request("prototype",selected),owner);expect(plan.target.lto).toBe(selected[0]===localCases.package?false:"thin");}
 }finally{db.close();}
});
