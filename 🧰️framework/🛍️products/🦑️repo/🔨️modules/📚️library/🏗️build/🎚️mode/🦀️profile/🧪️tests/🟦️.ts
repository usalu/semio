import{test,expect}from"bun:test";
import Ajv from"ajv";
import ts from"typescript";
import TOML from"@iarna/toml";
import{Database}from"bun:sqlite";
import{existsSync,readFileSync}from"node:fs";
import{join}from"node:path";
import{validateJsonSchemaSubset}from"@semio-tech/schema-validator-ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import constraints from"../📋️constraints/🔣️.json"with{type:"json"};
const compile=(name:keyof typeof schema.definitions)=>new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/"+name});
const links=schema.definitions.PolicyProtocol.const.componentLinks;
const leanOracle=(db:Database,mode:string,compositions:readonly string[])=>{
 const exceptions=mode==="release"?(links.release.thin as readonly {package:string}[]).map(row=>row.package):links.prototype.lean,base=mode==="release"?links.release.default:links.prototype.default;
 return (db.query("select case when ?1='lean' then (case when exists(select 1 from json_each(?2) c join json_each(?3) t on t.value=c.value) then 'thin' else 'off' end) else (case when exists(select 1 from json_each(?2) c where not exists(select 1 from json_each(?3) a where a.value=c.value)) then 'thin' else 'off' end) end lto").get(base,JSON.stringify(compositions),JSON.stringify(exceptions)) as {lto:string}).lto;
};
function browserPackages():string[]{const directory="🧰️framework/🔨️modules/🖱️ui/🖌️render/🏗️build/🕸️browser",data=JSON.parse(readFileSync(join(process.cwd(),directory,"🔣️.json"),"utf8")),schema=JSON.parse(readFileSync(join(process.cwd(),directory,"🧬️schema/🔣️.json"),"utf8"));if(!new Ajv({strict:true}).validate<{hotPackages:string[]}>(schema,data))throw Error("Authored closed browser package constraints required");return data.hotPackages;}


test("neutral compiler intent plans admit exactly two mode names without caller optimization authority",()=>{
 const request=compile("Request"),plan=compile("Plan"),database=new Database(":memory:");try{for(const row of corpus.requests){expect(request(row.request)).toBe(row.accept);expect(validateJsonSchemaSubset(schema.definitions.Request,row.request,schema).length===0).toBe(row.accept);const value=JSON.stringify(row.request),oracle=database.query("select json_extract(?1,'$.mode') in ('prototype','release') and json_extract(?1,'$.version')=1 and not exists(select 1 from json_each(?1) where key not in ('version','mode','target','role','operation')) and case json_extract(?1,'$.role') when 'component' then json_extract(?1,'$.target')='wasm32-wasip2' when 'browser' then json_extract(?1,'$.target')='wasm32-unknown-unknown' else json_extract(?1,'$.target') not like 'wasm%' end admitted").get(value)as{admitted:number};expect(Boolean(oracle.admitted)).toBe(row.accept);}for(const row of[...corpus.plans,...corpus.invalidPlans]){const accepted=corpus.plans.includes(row as typeof corpus.plans[number]);expect(plan(row)).toBe(accepted);expect(validateJsonSchemaSubset(schema.definitions.Plan,row,schema).length===0).toBe(accepted);const oracle=database.query("select json_extract(?1,'$.profile')=json_extract(?1,'$.request.mode') and json_extract(?1,'$.profile') in ('prototype','release') and not exists(select 1 from json_each(?1) where key not in ('version','request','profile')) admitted").get(JSON.stringify(row))as{admitted:number};expect(Boolean(oracle.admitted)).toBe(accepted);}expect(compile("Protocol")(schema.definitions.Protocol.const)).toBe(true);}finally{database.close();}
});

test("neutral Cargo profile precedence fixtures preserve independent TOML and SQLite expected observations",()=>{
 const validate=compile("PrecedenceCase"),database=new Database(":memory:");try{database.exec("create table layers(origin text,rank integer,value text)");for(const row of corpus.precedence){expect(validate(row)).toBe(true);const manifest=Bun.TOML.parse(row.manifest)as any,configuration=Bun.TOML.parse(row.configuration)as any;expect(manifest).toEqual(TOML.parse(row.manifest));expect(configuration).toEqual(TOML.parse(row.configuration));database.exec("delete from layers");for(const layer of row.layers){const profile=manifest.profile[row.profile],actual=layer.origin==="profile"?profile["opt-level"]:layer.origin==="build-override"?profile["build-override"]["opt-level"]:layer.origin==="named-package"?(profile.package??manifest.profile.dev.package).leaf["opt-level"]:layer.origin==="config"?configuration.profile[row.profile]["opt-level"]:layer.origin==="environment"?Reflect.get(row.environment,"CARGO_PROFILE_"+row.profile.toUpperCase()+"_OPT_LEVEL"):layer.value;expect(String(actual)).toBe(layer.value);database.query("insert into layers values(?,?,?)").run(layer.origin,layer.rank,layer.value);}expect(database.query("select value from layers order by rank desc limit 1").get()).toEqual({value:row.expectedOptLevel});}expect(corpus.precedence.length).toBeLessThanOrEqual(schema.definitions.Protocol.const.maximumCases);}finally{database.close();}
});

test("current Cargo profile vocabulary uses only the two authored intents",()=>{
 const unexpected:Record<string,string[]>={};for(const path of corpus.currentSource.roots){const source=readFileSync(join(process.cwd(),path),"utf8"),manifest=Bun.TOML.parse(source)as any;expect(manifest).toEqual(TOML.parse(source));const names=Object.keys(manifest.profile??{}).filter(name=>!corpus.currentSource.allowedAuthoredProfiles.includes(name));if(names.length)unexpected[path]=names.sort();}expect(unexpected).toEqual({});
});

test("current prototype host inheritance has the compile-speed build override baseline",()=>{
 const observations:Record<string,number>={};for(const path of corpus.currentSource.roots){const source=readFileSync(join(process.cwd(),path),"utf8"),manifest=Bun.TOML.parse(source)as any;expect(manifest).toEqual(TOML.parse(source));const value=manifest.profile?.prototype?.["build-override"]?.["opt-level"]??manifest.profile?.dev?.["build-override"]?.["opt-level"]??0;observations[path]=value;}expect(Object.values(observations)).toEqual(corpus.currentSource.roots.map(()=>corpus.currentSource.prototypeBuildOptLevel));
});

test("neutral derived producer roles preserve authored package constraints and stable policy identities",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),validate=compile("PolicyRequest"),database=new Database(":memory:"),group=constraints.groups.repository;try{database.exec("create table constraints(package text primary key,level text,origin text)");for(const row of corpus.policyCases){expect(validate(row.request)).toBe(true);const plan=planCargoProfilePolicyV1(row.request,{kind:"repository",owner:"Cargo.toml"});expect(String(plan.role)).toBe(row.role);expect(String(plan.profile)).toBe(row.request.mode);expect(String(plan.target.optLevel)).toBe(row.optLevel);expect<unknown>(plan.target.debug).toBe(row.debug);if("lto" in row)expect<unknown>(plan.target.lto).toBe(row.lto);expect(plan.preserved).toEqual(schema.definitions.PolicyProtocol.const.preserved);expect(plan.requiresConsumedView).toBe(true);expect(compile("PolicyPlan")(plan)).toBe(true);expect(validateJsonSchemaSubset(schema.definitions.PolicyPlan,plan,schema)).toEqual([]);expect(Object.isFrozen(plan.packageOverrides)).toBe(true);database.exec("delete from constraints");if(row.request.mode==="prototype")for(const item of group.native)database.query("insert or replace into constraints values(?,?,?)").run(item.package,item.optLevel,"native");if(row.role==="component"||row.role==="browser")for(const item of group.wasm)database.query("insert or replace into constraints values(?,?,?)").run(item.package,item.optLevel,"wasm");if(row.request.mode==="prototype"&&row.role==="browser")for(const name of browserPackages())database.query("insert or replace into constraints values(?,?,?)").run(name,"3","browser-canvas");expect(JSON.stringify(plan.packageOverrides.map(value=>({package:value.package,level:value.optLevel,origin:value.origin})))).toBe(JSON.stringify(database.query("select package,level,origin from constraints order by package").all()));expect(plan.digest).toMatch(/^[0-9a-f]{64}$/u);const{digest,...content}=plan;expect(new Bun.CryptoHasher("sha256").update(JSON.stringify({protocol:schema.definitions.PolicyProtocol.const,content})).digest("hex")).toBe(digest);expect(planCargoProfilePolicyV1(row.request,{kind:"repository",owner:"Cargo.toml"}).digest).toBe(plan.digest);expect(planCargoProfilePolicyV1(row.request,{kind:"repository",owner:"🧰️framework/Cargo.toml"}).digest).not.toBe(plan.digest);}for(const row of corpus.policyRejected){expect(validate(row)).toBe(false);expect(()=>planCargoProfilePolicyV1(row,{kind:"repository",owner:"Cargo.toml"})).toThrow();}expect(()=>planCargoProfilePolicyV1(corpus.policyCases[0]!.request,{kind:"repository",owner:"Cargo.toml",text:corpus.policyManifest})).toThrow();}finally{database.close();}
});

test("component vectors agree with SQLite's independent composition selection",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),db=new Database(":memory:");try{for(const row of corpus.policyCases.filter(row=>row.name.includes("pdf")||row.name.includes("stdio-bim")||row.name.includes("raster")||row.name.includes("playbook"))){const request=row.request,oracle={lto:leanOracle(db,request.mode,request.compositions!)};expect<unknown>(oracle.lto,row.name).toBe(row.lto);expect<unknown>(planCargoProfilePolicyV1(request,{kind:"repository",owner:"🌎️hub/Cargo.toml"}).target.lto,row.name).toBe(oracle.lto);}}finally{db.close();}
});

test("neutral current authored package rows remain complete across growing workspace owners",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts");for(const owner of["Cargo.toml","🧰️framework/Cargo.toml","🌎️hub/Cargo.toml"]){const group=constraints.groups[constraints.owners[owner as keyof typeof constraints.owners]as keyof typeof constraints.groups];for(const producer of["artifact","wasm-component"]){const request={version:1,mode:"prototype",target:producer==="artifact"?"aarch64-apple-darwin":"wasm32-wasip2",producer,operation:"build"},actual=planCargoProfilePolicyV1(request,{owner,kind:"repository"}),expected=new Map<string,string>();for(const row of group.native)expected.set(row.package,row.optLevel);if(producer==="wasm-component")for(const row of group.wasm)expected.set(row.package,row.optLevel);expect(actual.packageOverrides.map(value=>[value.package,value.optLevel])).toEqual([...expected].sort(([left],[right])=>left<right?-1:left>right?1:0));expect(actual.authoredConstraints.filter(value=>value.origin==="wasm")).toHaveLength(group.wasm.length);expect(actual.workspaceOwner).toBe(owner);}}
});


test("neutral policy identity ignores request key insertion order and bounds combined package constraints",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),request=corpus.policyCases[0]!.request,input={kind:"repository",owner:"Cargo.toml"},baseline=planCargoProfilePolicyV1(request,input);expect(planCargoProfilePolicyV1(Object.fromEntries(Object.entries(request).reverse()),input).digest).toBe(baseline.digest);for(const replacement of[{...request,mode:"release"},{...request,operation:"test"},{...request,target:"x86_64-pc-windows-msvc"},{...request,producer:"descriptor-emitter"}])expect(planCargoProfilePolicyV1(replacement,input).digest).not.toBe(baseline.digest);expect(()=>planCargoProfilePolicyV1(request,{kind:"repository",owner:"unregistered/Cargo.toml"})).toThrow();expect(()=>planCargoProfilePolicyV1(request,{kind:"repository",owner:"Cargo.toml",text:" ".repeat(262145)})).toThrow();
});


test("neutral repository profile policy has one domain owner outside generic Process",()=>{
 const row=corpus.sourceOwnership,database=new Database(":memory:");try{const observed=database.query("select case when instr(?1,'/🛍️products/🦑️repo/')>0 and instr(?1,'/📚️library/🏗️build/🎚️mode/')>0 then 'repository' else 'generic' end owner").get(row.directory)as{owner:string};expect(observed.owner).toBe(row.owner);for(const file of row.files)expect(existsSync(join(process.cwd(),row.directory,file)),file).toBe(true);expect(existsSync(join(process.cwd(),row.forbiddenDirectory))).toBe(false);const primitive=ts.createSourceFile(row.primitive,readFileSync(join(process.cwd(),row.primitive),"utf8"),ts.ScriptTarget.ES2022,true),dependencies=primitive.statements.flatMap(statement=>ts.isImportDeclaration(statement)&&ts.isStringLiteral(statement.moduleSpecifier)?[statement.moduleSpecifier.text]:[]);expect(dependencies.some(path=>path.includes("🖱️ui")||path.includes("🛍️products")||path.includes("🦀️profile"))).toBe(false);}finally{database.close();}
});
import argumentCases from "./⚙️arguments/🔣️.json" with {type:"json"};
import argumentSchema from "./⚙️arguments/🧬️schema/🔣️.json" with {type:"json"};
import roleCases from "./⚙️arguments/🎭️roles/🔣️.json" with {type:"json"};
import roleSchema from "./⚙️arguments/🎭️roles/🧬️schema/🔣️.json" with {type:"json"};

test("neutral Cargo profile fixtures retain explicit dependency context and identical admitted settings",async()=>{
 const {createCargoProfileFixtureV1}=await import("./⚙️arguments/📥️fixture/🟦️.ts");
 expect(new Ajv({strict:true}).validate(argumentSchema,argumentCases)).toBe(true);
 for(const row of argumentCases.cases)for(const context of argumentCases.contexts){const fixture=createCargoProfileFixtureV1(row,context),sources=new Map(fixture.files.map(file=>[file.path,file.content])),root=TOML.parse(sources.get("Cargo.toml")!)as{workspace:{members:string[]};dependencies?:Record<string,{path:string}>;profile:Record<string,unknown>},configuration=TOML.parse(sources.get(".cargo/config.toml")!)as{profile:Record<string,unknown>};expect(root.workspace.members).toEqual(context==="dependency"?["leaf"]:[]);expect(root.dependencies?.profile_dependency?.path??null).toBe(context==="dependency"?"leaf":null);expect(configuration.profile[row.profile]).toEqual(row.settings);expect(root.profile[row.profile]).toEqual({...row.settings,...(row.profile==="prototype"?{inherits:"dev"}:{})});expect(fixture.crates).toEqual(context==="dependency"?["profile_dependency","profile_arguments"]:["profile_arguments"]);if(context==="dependency"){const leaf=TOML.parse(sources.get("leaf/Cargo.toml")!)as{package:{name:string};lib:{"crate-type":string[]}};expect(leaf.package.name).toBe("profile_dependency");expect(leaf.lib["crate-type"]).toEqual(["rlib"]);expect(sources.get("lib.rs")).toContain("profile_dependency::value()");}expect(fixture.files.reduce((bytes,file)=>bytes+Buffer.byteLength(file.content),0)).toBeLessThanOrEqual(16384);expect(Object.isFrozen(fixture)&&Object.isFrozen(fixture.files)&&fixture.files.every(Object.isFrozen)).toBe(true);}
 expect(()=>createCargoProfileFixtureV1(argumentCases.cases[0],"host")).toThrow();expect(()=>createCargoProfileFixtureV1({...argumentCases.cases[0],settings:{...argumentCases.cases[0]?.settings,lto:"unknown"}},"single")).toThrow();
});

test("neutral compiler role fixtures distinguish real host and shared host-target dependencies",async()=>{
 const{createCargoProfileRoleFixtureV1}=await import("./⚙️arguments/🎭️roles/📥️fixture/🟦️.ts");expect(new Ajv({strict:true}).validate(roleSchema,roleCases)).toBe(true);
 for(const row of argumentCases.cases.filter(row=>roleCases.cases.includes(row.name)))for(const context of roleCases.contexts){const fixture=createCargoProfileRoleFixtureV1(row,context),files=new Map(fixture.files.map(file=>[file.path,file.content])),manifest=TOML.parse(files.get("Cargo.toml")!)as{workspace:{members:string[]};dependencies?:Record<string,{path:string}>;"build-dependencies":Record<string,{path:string}>;profile:Record<string,unknown>},override={"opt-level":Number(roleCases.hostBaseline.optLevel),"codegen-units":roleCases.hostBaseline.codegenUnits,debug:roleCases.hostBaseline.debug};expect(manifest.workspace.members).toEqual(["leaf"]);expect(manifest["build-dependencies"].profile_dependency?.path).toBe("leaf");expect(manifest.dependencies?.profile_dependency?.path??null).toBe(context==="dual"?"leaf":null);expect(manifest.profile[row.profile]).toEqual({...row.settings,"build-override":override,...(row.profile==="prototype"?{inherits:"dev"}:{})});expect((TOML.parse(files.get(".cargo/config.toml")!)as{profile:Record<string,unknown>}).profile[row.profile]).toEqual({...row.settings,"build-override":override});expect(files.get("build.rs")).toContain("profile_dependency::value()");expect(files.get("lib.rs")!.includes("profile_dependency::value()")).toBe(context==="dual");expect(fixture.libraryUnits).toBe(context==="dual"?3:2);expect(fixture.files.reduce((sum,file)=>sum+Buffer.byteLength(file.content),0)).toBeLessThanOrEqual(roleCases.maximumSourceBytes);expect(Object.isFrozen(fixture)&&Object.isFrozen(fixture.files)&&fixture.files.every(Object.isFrozen)).toBe(true);}
 expect(()=>createCargoProfileRoleFixtureV1(argumentCases.cases[0],"single")).toThrow();expect(()=>createCargoProfileRoleFixtureV1({...argumentCases.cases[0],unexpected:true},"host")).toThrow();
});

test("neutral local LTO fixtures retain false as distinct from disabled LTO",async()=>{
 const{createCargoProfileFixtureV1}=await import("./⚙️arguments/📥️fixture/🟦️.ts"),rows=argumentCases.cases.filter(row=>row.name.endsWith("-local"));expect(rows.map(row=>row.name)).toEqual(["prototype-local","release-local"]);expect(new Ajv({strict:true}).validate(argumentSchema,argumentCases)).toBe(true);
 for(const row of rows)for(const context of argumentCases.contexts){const fixture=createCargoProfileFixtureV1(row,context),files=new Map(fixture.files.map(file=>[file.path,file.content])),manifest=TOML.parse(files.get("Cargo.toml")!)as{profile:Record<string,{lto:unknown;"codegen-units":unknown}>};expect(manifest.profile[row.profile]?.lto).toBe(false);expect(manifest.profile[row.profile]?.["codegen-units"]).toBe(row.settings["codegen-units"]);expect(Bun.TOML.parse(files.get("Cargo.toml")!)).toEqual(TOML.parse(files.get("Cargo.toml")!));expect(Object.isFrozen(fixture.files)).toBe(true);}
});

test("the energy component final links under the lean release row: no thin LTO over the bitcode of its whole Energy closure",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),request=(compositions:string[])=>({version:1,mode:"release",target:"wasm32-wasip2",producer:"wasm-component",operation:"build",compositions}),settings=schema.definitions.PolicyProtocol.const.settings,owner={kind:"repository",owner:"🌎️hub/Cargo.toml"} as const;
 const plan=planCargoProfilePolicyV1(request(["semio-hub-energy-component"]),owner);
 expect<unknown>(plan.target).toEqual(settings["component-lean"]);expect(plan.target.lto).toBe("off");expect(schema.definitions.PolicyProtocol.const.componentLinks.release.default).toBe("lean");
 expect(planCargoProfilePolicyV1(request(["semio-hub-energy-component","semio-hub-bim-component"]),owner).target.lto).toBe("off");
});

test("every norm component final links under the lean prototype row: no thin LTO over its 800-unit closure, and a component off the list keeps the prototype row",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),request=(compositions:string[])=>({version:1,mode:"prototype",target:"wasm32-wasip2",producer:"wasm-component",operation:"build",compositions}),settings=schema.definitions.PolicyProtocol.const.settings,owner={kind:"repository",owner:"🌎️hub/Cargo.toml"} as const;
 const norms=["semio-hub-norm-component","semio-hub-norm-energy-component","semio-hub-norm-eurocode-component","semio-hub-norm-eurocode-materials-component","semio-hub-norm-eurocode-structural-component"];
 for(const name of norms){const plan=planCargoProfilePolicyV1(request([name]),owner);expect<unknown>(plan.target).toEqual(settings["component-lean"]);expect(plan.target.lto).toBe("off");expect(schema.definitions.PolicyProtocol.const.componentLinks.prototype.lean).toContain(name);}
 expect(planCargoProfilePolicyV1(request(norms),owner).target as unknown).toEqual(settings["component-lean"]);
 expect(planCargoProfilePolicyV1(request(["semio-hub-energy-component"]),owner).target as unknown).toEqual(settings["component-lean"]);
 expect(planCargoProfilePolicyV1(request(["semio-hub-norm-component","semio-hub-energy-component"]),owner).target as unknown).toEqual(settings["component-lean"]);
 expect(planCargoProfilePolicyV1(request(["semio-hub-stdio-binary-component"]),owner).target as unknown).toEqual(settings["prototype-component"]);
 expect(planCargoProfilePolicyV1(request(["semio-hub-norm-component","semio-hub-stdio-binary-component"]),owner).target as unknown).toEqual(settings["prototype-component"]);
});

test("CAD prototype uses lean Wasm while release and other prototype profiles retain their policy",async()=>{
 const{planCargoProfilePolicyV1}=await import("../🟦️.ts"),owner={kind:"repository",owner:"🌎️hub/Cargo.toml"} as const;
 const plan=(mode:string,name:string)=>planCargoProfilePolicyV1({version:1,mode,target:"wasm32-wasip2",producer:"wasm-component",operation:"build",compositions:[name]},owner);
 expect(plan("prototype","semio-hub-cad-component").target.lto).toBe("off");
 expect(plan("prototype","semio-hub-energy-component").target.lto).toBe("off");
 expect(plan("prototype","semio-hub-stdio-binary-component").target.lto).toBe("thin");
 expect(plan("release","semio-hub-cad-component").target.lto).toBe("off");
});

test("large Norm release links select the existing component profile without LTO", async () => {
 const { renderCargoProfileConfigurationV1 } = await import("../🟦️.ts");
 const db = new Database(":memory:");
 try {
  for (const { compositions, lto } of corpus.normReleaseLinks) {
   const request = { version: 1, mode: "release", target: "wasm32-wasip2", producer: "wasm-component", operation: "build", compositions };
   expect(compile("PolicyRequest")(request)).toBe(true);
   const oracle = { lto: leanOracle(db, "release", compositions) };
   expect(oracle.lto).toBe(lto);
   const { selectors } = renderCargoProfileConfigurationV1(request, "🌎️hub/Cargo.toml", "repository");
   expect(TOML.parse(selectors.join("\n"))).toMatchObject({ profile: { release: { lto, "opt-level": "s", "codegen-units": 16 } } });
  }
 } finally { db.close(); }
});

test("the GIS shell components use the lean profile alone or together", async () => {
 const { renderCargoProfileConfigurationV1 } = await import("../🟦️.ts");
 const { settings } = schema.definitions.PolicyProtocol.const;
 const packages = ["semio-hub-gis-component", "semio-hub-space-component", "semio-hub-stdio-component", "semio-hub-stdio-text-component"];
 for (const mode of ["prototype", "release"]) {
  for (const compositions of [packages, ...packages.map(name => [name])]) {
   const request = { version: 1, mode, target: "wasm32-wasip2", producer: "wasm-component", operation: "build", compositions };
   const { plan, selectors } = renderCargoProfileConfigurationV1(request, "🌎️hub/Cargo.toml", "repository");
   expect<unknown>(plan.target).toEqual(settings["component-lean"]);
   expect(TOML.parse(selectors.join("\n"))).toMatchObject({ profile: { [mode]: { lto: "off", debug: 0 } } });
  }
 }
});

test("neutral authored profiles carry no debuginfo, so rustc keeps no codegen objects of a linked unit and the linker holds no DWARF",()=>{
 const settings=schema.definitions.PolicyProtocol.const.settings as Record<string,{debug:number}>;
 for(const[name,row]of Object.entries(settings))expect(row.debug,name).toBe(0);
 const{renderCargoProfileConfigurationV1}=require("../🟦️.ts"),rendered=renderCargoProfileConfigurationV1({version:1,mode:"prototype",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},"Cargo.toml","repository");
 expect(rendered.selectors).toContain("profile.prototype.debug=0");expect(rendered.selectors.some((value:string)=>value.includes("split-debuginfo"))).toBe(false);
});


test("native Hub release verifies the authored binary codegen setting",async()=>{const {renderCargoProfileConfigurationV1,verifyCargoProfileConfigurationV1}=await import("../🟦️.ts"),fixture=JSON.parse(readFileSync(join(import.meta.dir,"🔣️hub-release-codegen.json"),"utf8"));for(const row of fixture.cases){const request={version:1,mode:row.mode,target:row.target,producer:row.producer,operation:"build"},rendered=renderCargoProfileConfigurationV1(request,row.owner,row.kind),document=rendered.selectors.join("\n"),actual=Bun.TOML.parse(document) as any;expect(actual).toEqual(TOML.parse(document));expect(actual.profile[row.mode].package?.[fixture.package]?.["codegen-units"]).toBe(row.selected?fixture.units:undefined);expect(compile("PolicyPlan")(rendered.plan)).toBe(true);verifyCargoProfileConfigurationV1(rendered,actual);if(row.selected){expect(actual.profile.release["opt-level"]).toBe(3);expect(actual.profile.release.lto).toBe("off");expect(actual.profile.release["codegen-units"]).toBe(1);actual.profile.release.package[fixture.package]["codegen-units"]=1;expect(()=>verifyCargoProfileConfigurationV1(rendered,actual)).toThrow();}}});

test("the actual Hub manifest resolves its native release override owner",async()=>{const {cargoWorkspaceForManifest}=await import("@semio-tech/repo-lib/cargo/workspaces/cargo"),{renderCargoProfileConfigurationV1}=await import("../🟦️.ts"),owner=cargoWorkspaceForManifest(process.cwd(),"🌎️hub/📦️packages/🦀️rust/Cargo.toml").manifest,plan=renderCargoProfileConfigurationV1({version:1,mode:"release",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},owner,"repository");expect(owner).toBe("🌎️hub/Cargo.toml");expect(Bun.TOML.parse(plan.selectors.join("\n"))).toEqual(TOML.parse(plan.selectors.join("\n")));expect(plan.selectors).toContain('profile.release.package."semio-hub".codegen-units=8');expect(plan.selectors).toContain('profile.release.lto="off"');});

test("native Hub release verifies the authored TXT and Map Editor codegen settings",async()=>{
 const{renderCargoProfileConfigurationV1,verifyCargoProfileConfigurationV1}=await import("../🟦️.ts"),fixture=JSON.parse(readFileSync(join(import.meta.dir,"🔣️release-codegen.json"),"utf8"));
 for(const row of fixture.cases){const request={version:1,mode:row.mode,target:row.target,producer:row.producer,operation:"build"},rendered=renderCargoProfileConfigurationV1(request,row.owner,row.kind),document=rendered.selectors.join("\n"),actual=Bun.TOML.parse(document)as any;expect(actual).toEqual(TOML.parse(document));expect(actual.profile[row.mode].package?.[fixture.package]?.["codegen-units"]).toBe(row.selected?fixture.units:undefined);expect(actual.profile[row.mode].package?.[fixture.mapPackage]?.["codegen-units"]).toBe(row.selected?fixture.units:undefined);expect(compile("PolicyPlan")(rendered.plan)).toBe(true);verifyCargoProfileConfigurationV1(rendered,actual);if(row.selected){expect(Object.keys(actual.profile.release.package).sort()).toEqual([...fixture.hubReleasePackages].sort());expect(actual.profile.release.package[fixture.mapPackage]["codegen-units"]).toBe(fixture.units);const tampered=structuredClone(actual);tampered.profile.release.package[fixture.mapPackage]["codegen-units"]=1;expect(()=>verifyCargoProfileConfigurationV1(rendered,tampered)).toThrow();expect(actual.profile.release["opt-level"]).toBe(3);expect(actual.profile.release.lto).toBe(row.owner==="🌎️hub/Cargo.toml"?"off":"thin");expect(actual.profile.release["codegen-units"]).toBe(1);actual.profile.release.package[fixture.package]["codegen-units"]=1;expect(()=>verifyCargoProfileConfigurationV1(rendered,actual)).toThrow();}}
});

test("native MCP release uses the authored bounded codegen setting",async()=>{const {renderCargoProfileConfigurationV1,verifyCargoProfileConfigurationV1}=await import("../🟦️.ts"),fixture=JSON.parse(readFileSync(join(import.meta.dir,"🔣️mcp-release-codegen.json"),"utf8"));for(const row of fixture.cases){const request={version:1,mode:row.mode,target:row.target,producer:row.producer,operation:"build"},rendered=renderCargoProfileConfigurationV1(request,row.owner,row.kind),document=rendered.selectors.join("\n"),actual=Bun.TOML.parse(document) as any;expect(actual).toEqual(TOML.parse(document));expect(actual.profile[row.mode].package?.[fixture.package]?.["codegen-units"]).toBe(row.selected?fixture.units:undefined);expect(compile("PolicyPlan")(rendered.plan)).toBe(true);verifyCargoProfileConfigurationV1(rendered,actual);if(row.selected){expect(actual.profile.release["opt-level"]).toBe(3);expect(actual.profile.release.lto).toBe("thin");expect(actual.profile.release["codegen-units"]).toBe(1);actual.profile.release.package[fixture.package]["codegen-units"]=1;expect(()=>verifyCargoProfileConfigurationV1(rendered,actual)).toThrow();}}});


test("interactive guest hot crates compile at opt-level 3 for wasm in prototype and release",async()=>{
 const{renderCargoProfileConfigurationV1}=await import("../🟦️.ts"),hot=["semio-framework-2d-booleans","semio-framework-2d-path-flatten","semio-framework-2d-path-stroke","semio-framework-job-context","semio-framework-job-clock","semio-framework-value-retained-work","semio-s-artifact-draw-drawing-scene","semio-s-artifact-draw-drawing-scene-paint"];
 for(const owner of["Cargo.toml","🧰️framework/Cargo.toml","🌎️hub/Cargo.toml"])for(const mode of["prototype","release"]){
  const rendered=renderCargoProfileConfigurationV1({version:1,mode,target:"wasm32-wasip2",producer:"wasm-component",operation:"build"},owner,"repository"),parsed=TOML.parse(rendered.selectors.join("\n"))as any;
  for(const name of hot)expect(parsed.profile[mode].package[name]["opt-level"]).toBe(3);
 }
 const native=TOML.parse(renderCargoProfileConfigurationV1({version:1,mode:"release",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},"🌎️hub/Cargo.toml","repository").selectors.join("\n"))as any;
 expect(native.profile.release.package?.["semio-framework-2d-booleans"]).toBeUndefined();
});

test("native prototype host crates on the guest poll and retirement hot path compile at opt-level 3",async()=>{
 const{renderCargoProfileConfigurationV1}=await import("../🟦️.ts"),hot=["semio-framework-job-context-ledger","semio-framework-value-retirement-frontier","semio-framework-value-paged-list","semio-framework-job-context-step","semio-framework-kernel","semio-plugin-host-wake-driver","semio-plugin-host-wake-root"];
 for(const owner of["Cargo.toml","🧰️framework/Cargo.toml","🌎️hub/Cargo.toml"]){
  const rendered=renderCargoProfileConfigurationV1({version:1,mode:"prototype",target:"aarch64-apple-darwin",producer:"artifact",operation:"build"},owner,"repository"),parsed=TOML.parse(rendered.selectors.join("\n"))as any;
  for(const name of hot)expect(parsed.profile.prototype.package[name]["opt-level"],owner+" "+name).toBe(3);
 }
});

test("a release component builds the packages its workspace declares as compute-heavy at opt-level 3, and nothing else changes",async()=>{
 const law=(await import("./🧮️compute/🔣️.json",{with:{type:"json"}})).default;
 const{cargoWorkspaceComputePackagesV1,renderCargoProfileConfigurationV1}=await import("../🟦️.ts");
 const compute=cargoWorkspaceComputePackagesV1(law.manifest);
 for(const row of law.cases){
  const request={version:1,mode:row.mode,target:row.target,producer:"artifact",operation:"build"};
  const plain=renderCargoProfileConfigurationV1(request,law.owner,"repository").selectors,declared=renderCargoProfileConfigurationV1(request,law.owner,"repository",compute).selectors;
  expect(declared.filter(selector=>!plain.includes(selector))).toEqual(row.fragment);
  expect(plain.filter(selector=>!declared.includes(selector))).toEqual([]);
 }
 const workspace=TOML.parse(readFileSync(join(import.meta.dir,"../../../../../../../../..",law.owner),"utf8"));
 expect(cargoWorkspaceComputePackagesV1(workspace).length).toBeGreaterThan(0);
 expect(()=>cargoWorkspaceComputePackagesV1({workspace:{metadata:{semio:{compute:{packages:["bad name"]}}}}})).toThrow();
});
