import profileSchema from"../../🧬️schema/🔣️.json"with{type:"json"};
import{parseArgs}from"node:util";
import{runtimeActorCargoArgumentsV1}from"../../../../../🔍️discovery/🕸️runtime/🔎️verification/🎭️actor/🟦️.ts";
import"@semio-tech/process/routing";
import{registerBuildTestLawV1}from"@semio-tech/process/testing/invocation";
import{createIssuedResourceControlV1,withIssuedResourceOperationV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{mkdtempSync,mkdirSync,writeFileSync,rmSync,readFileSync,realpathSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,dirname,resolve}from"node:path";
import{test,expect}from"bun:test";
import{createHash}from"node:crypto";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import ts from"typescript";
import TOML from"@iarna/toml";
import schema from"../../📋️constraints/🧬️schema/🔣️.json"with{type:"json"};
import data from"../../📋️constraints/🔣️.json"with{type:"json"};
import corpus from"./🔣️.json"with{type:"json"};
import{declareLibraryBuildTestEnvelopeV1}from"../../../../../🧪️testing/🪪️native-birth/🟦️.ts";
import{existsSync as existsRootV1}from"node:fs";import{dirname as dirnameRootV1,join as joinRootV1}from"node:path";
const repositoryRootV1=(()=>{let directory=import.meta.dir;while(!existsRootV1(joinRootV1(directory,"MODULE.bazel"))&&dirnameRootV1(directory)!==directory)directory=dirnameRootV1(directory);return directory;})();
declareLibraryBuildTestEnvelopeV1({suite:"build-targets-selection"});

/** 📋️ Historical package constraints remain exact closed DATA after their Cargo selector tables retire. */
test("neutral consumed Cargo profile policy preserves every actual workspace constraint inventory",async()=>{
 const policy=await import("../../🟦️.ts"),read=policy.cargoProfileConstraintsForOwnerV1;expect(typeof read).toBe("function");if(typeof read!=="function")throw Error("Actual canonical profile constraint owner required");const database=new Database(":memory:");database.exec("create table owners(path text primary key,native integer,wasm integer);create table rows(origin text,name text,level text,primary key(origin,name))");
 try{
  type Group=Readonly<Record<"native"|"wasm",readonly Readonly<{package:string;optLevel:string}>[]>>;
  const groups=data.groups as unknown as Readonly<Record<string,Group>>,compare=(a:{origin:string;name:string},b:{origin:string;name:string})=>a.origin.localeCompare(b.origin)||a.name.localeCompare(b.name);
  database.exec("create table oracle(owner text,origin text,name text,level text)");
  for(const[owner,group]of Object.entries(data.owners))for(const origin of["native","wasm"]as const)for(const row of groups[group]![origin])database.query("insert into oracle values(?,?,?,?)").run(owner,origin,row.package,row.optLevel);
  expect(corpus.owners.map(owner=>owner.manifest).sort()).toEqual(Object.keys(data.owners).sort());
  for(const owner of corpus.owners){
   const actual=read(owner.manifest)as readonly Readonly<{package:string;optLevel:string;origin:string}>[],rows=actual.map(value=>({origin:value.origin,name:value.package,level:value.optLevel})).sort(compare);
   const expected=(database.query("select origin,name,level from oracle where owner = ?").all(owner.manifest)as{origin:string;name:string;level:string}[]).sort(compare);
   expect(rows,owner.manifest).toEqual(expected);
   expect(createHash("sha256").update(JSON.stringify(rows)).digest("hex"),owner.manifest).toBe(createHash("sha256").update(JSON.stringify(expected)).digest("hex"));
   const counts=database.query("select coalesce(sum(origin='native'),0) native,coalesce(sum(origin='wasm'),0) wasm from oracle where owner = ?").get(owner.manifest)as{native:number;wasm:number};
   expect({native:rows.filter(row=>row.origin==="native").length,wasm:rows.filter(row=>row.origin==="wasm").length}).toEqual(counts);
   database.query("insert into owners values(?,?,?)").run(owner.manifest,counts.native,counts.wasm);
   expect(Object.isFrozen(actual)&&actual.every(Object.isFrozen)).toBe(true);
  }
  expect(database.query("select count(*) count from owners").get()).toEqual({count:Object.keys(data.owners).length});
  const shapes=new Map<string,number>();for(const group of Object.values(data.owners)){const shape=groups[group]!.native.length+","+groups[group]!.wasm.length;shapes.set(shape,(shapes.get(shape)??0)+1);}
  expect(new Map((database.query("select native,wasm,count(*) count from owners group by native,wasm").all()as{native:number;wasm:number;count:number}[]).map(row=>[row.native+","+row.wasm,row.count]))).toEqual(shapes);
  expect(()=>read("../Cargo.toml")).toThrow();expect(()=>read("unregistered/Cargo.toml")).toThrow();}finally{database.close();}
});

/** 🧊️ Imported schema and policy values are public DATA, never mutable private policy. */
test("neutral consumed Cargo profile constraints resist public DATA mutation",async()=>{
 const{cargoProfileConstraintsForOwnerV1}=await import("../../🟦️.ts");expect(new Ajv({strict:true}).validate(schema,data)).toBe(true);const groups=data.groups,before=cargoProfileConstraintsForOwnerV1("Cargo.toml"),group=data.owners["Cargo.toml"],limit=schema.definitions.Protocol.const.maximumPackageRows;
 try{data.owners["Cargo.toml"]="isolated";schema.definitions.Protocol.const.maximumPackageRows=0;expect(cargoProfileConstraintsForOwnerV1("Cargo.toml")).toBe(before);expect(before.length).toBe(groups[group as keyof typeof groups].native.length+groups[group as keyof typeof groups].wasm.length);}finally{data.owners["Cargo.toml"]=group;schema.definitions.Protocol.const.maximumPackageRows=limit;}
});

/** 🎚️ Two-intent selector bytes describe supported TOML values and preserve distinct host override semantics. */
test("neutral consumed Cargo profile renders exact inline TOML before compiler planning",async()=>{
 const api=await import("../../🟦️.ts"),render=Reflect.get(api,"renderCargoProfileConfigurationV1");expect(typeof render).toBe("function");if(typeof render!=="function")throw Error("Actual consumed profile renderer required");
 for(const row of corpus.rendering){const actual=render(row.request,"Cargo.toml","repository")as{selectors:readonly string[]},text=actual.selectors.join("\n"),parsed=TOML.parse(text)as{profile:Record<string,Record<string,unknown>>};expect(Bun.TOML.parse(text)).toEqual(parsed);const selected=parsed.profile[row.request.mode];if(!selected)throw Error("Exact selected profile required");const{package:packages,"build-override":host,...settings}=selected;expect(Object.keys(parsed.profile)).toEqual([row.request.mode]);expect(settings).toEqual(row.target);expect(host).toEqual(row.host);expect(host).not.toHaveProperty("lto");expect(actual.selectors.length*2).toBeLessThanOrEqual(512);expect(actual.selectors.every(value=>Buffer.byteLength(value)<=4096)).toBe(true);expect(Object.isFrozen(actual.selectors)).toBe(true);}
});

/** 🔢️ The actual descriptor and MCP workspaces optimize both interpreter crates and the native accounting crates whose monomorphised calls dominate guest driving. */
test("neutral consumed Cargo native interpreter and accounting profiles select the numeric leaf",async()=>{
 const {renderCargoProfileConfigurationV1}=await import("../../🟦️.ts");
 const database=new Database(":memory:");
 const packageNames=["semio-framework-2d-compute","semio-framework-actor-retained-context","semio-framework-actor-retained-turn","semio-framework-io-base64","semio-framework-job-clock","semio-framework-job-context","semio-framework-job-native-turn","semio-framework-job-payload","semio-framework-job-receiving","semio-framework-job-recorded-clock","semio-framework-job-return-budget","semio-framework-trace","semio-framework-value-control-contract","semio-framework-value-control-physical","semio-framework-value-retirement","semio-framework-value-source-turn","semio-plugin-host-poll","semio-plugin-host-poll-events","semio-plugin-host-poll-session","semio-plugin-host-wake","semio-plugin-interpreter","semio-plugin-interpreter-instance","semio-plugin-interpreter-numeric"];
 try {
  for(const row of corpus.nativeInterpreterProfiles) {
   const manifestPath=join(repositoryRootV1,row.manifest),text=readFileSync(manifestPath,"utf8");
   const manifest=TOML.parse(text) as {package:{name:string;workspace:string}};
   expect(Bun.TOML.parse(text)).toEqual(manifest);
   expect(manifest.package.name).toBe(row.packageName);
   const owner=join(dirname(manifestPath),manifest.package.workspace,"Cargo.toml");
   expect(owner).toBe(join(repositoryRootV1,row.workspaceOwner));
   for(const mode of ["prototype","release"] as const) {
    const request={version:1,mode,target:"aarch64-apple-darwin",producer:row.producer,operation:"build"};
    expect(new Ajv({strict:true}).validate(profileSchema.definitions.PolicyRequest,request)).toBe(true);
    const rendered=renderCargoProfileConfigurationV1(request,row.workspaceOwner,"repository");
    const selectors=rendered.selectors.join("\n"),parsed=TOML.parse(selectors) as {profile:Record<string,{"opt-level":number;package?:Record<string,{"opt-level":number}>}>};
    expect(Bun.TOML.parse(selectors)).toEqual(parsed);
    expect<unknown>(rendered.plan.role).toBe(row.role);
    const selected=parsed.profile[mode]!;
    const actual=database.query(`
      select value as name, coalesce(
        json_extract(?1, '$.package."' || value || '"."opt-level"'), json_extract(?1, '$."opt-level"')
      ) as level from json_each(?2)
    `).all(JSON.stringify(selected),JSON.stringify(packageNames));
    expect(actual).toEqual(packageNames.map(name=>({name,level:3})));
   }
  }
 }finally{database.close();}
});

/** 🎟️ Serialized receipts and copied fields cannot issue a live compiler configuration selector. */
test("neutral consumed Cargo selectors refuse every unissued view before effects",async()=>{
 const api=await import("../../../../../⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🚪️ingress/⚙️configuration/🟦️.ts"),apply=Reflect.get(api,"repositoryCargoConfigurationArgumentsV1");expect(typeof apply).toBe("function");if(typeof apply!=="function")throw Error("Actual private issued configuration argument owner required");
 for(const value of[Object.freeze({}),Object.freeze({version:1,digest:"0".repeat(64),directory:"/paid-looking/configuration",environment:Object.freeze({SEMIO_COMPILER_CAPACITY_HELD:"true"})}),JSON.parse(JSON.stringify({version:1,selectors:["profile.release.opt-level=0"],profile:{mode:"release"}}))])await expect(Promise.resolve().then(()=>apply(value,["build","--profile","release"]))).rejects.toMatchObject({code:"invalid",key:"caching.compiler.live-configuration-view-required",values:{}});
});

/** 🧭️ Real controlled Source reads retain actual nearest/explicit workspace selection through callback settlement. */
registerBuildTestLawV1("neutral consumed Cargo workspace selection uses bounded actual Original Source custody","sdk-fence",async original=>{
 const api=await import("../../../../../🗂️workspaces/🦀️cargo/🟦️.ts"),hold=Reflect.get(api,"withCargoWorkspaceSelectionV1");expect(typeof hold).toBe("function");if(typeof hold!=="function")throw Error("Actual bounded workspace selection owner required");const sink=realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());
 for(const row of corpus.workspaceSelection){const root=mkdtempSync(join(sink,"cps-")),database=new Database(":memory:");try{database.exec("create table owners(path text primary key)");for(const file of row.files){mkdirSync(dirname(join(root,file.path)),{recursive:true});writeFileSync(join(root,file.path),file.text);const parsed=TOML.parse(file.text)as{workspace?:unknown};expect(Bun.TOML.parse(file.text)).toEqual(parsed);if(parsed.workspace)database.query("insert into owners values(?)").run(file.path);}const leaf=TOML.parse(row.files.find(file=>file.path===row.manifest)!.text)as{package:{workspace?:string}},start=leaf.package.workspace===undefined?dirname(row.manifest):join(dirname(row.manifest),leaf.package.workspace),selected=database.query("select path from owners where path='Cargo.toml' or ?1=substr(path,1,length(path)-11) or ?1 like substr(path,1,length(path)-11)||'/%' order by length(path) desc limit 1").get(start)as{path:string};expect(selected.path).toBe(row.expected);await hold(root,row.manifest,createIssuedResourceControlV1(original,"profile:workspace-selection",0),async(view:{scope:{manifest:string};recheck():Promise<void>})=>{expect(view.scope.manifest).toBe(row.expected);await view.recheck();});}finally{database.close();rmSync(root,{recursive:true,force:true});}}
});

registerBuildTestLawV1("neutral consumed Cargo workspace selection retries a changed manifest extent and keeps captured text","sdk-fence",async original=>{
 const {withCargoWorkspaceSelectionV1}=await import("../../../../../🗂️workspaces/🦀️cargo/🟦️.ts"),sink=realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());
 for(const row of corpus.workspaceSelectionChurn.cases){
  const root=mkdtempSync(join(sink,"cps-")),manifest=join(root,"Cargo.toml"),database=new Database(":memory:");
  const render=(generation:string,padding:number)=>'[workspace]\n[workspace.metadata]\ngeneration="'+generation+'"\n'+(padding?"#"+"x".repeat(padding)+"\n":"");
  const before=render(row.before,row.beforePadding),after=render(row.after,row.afterPadding),control=createIssuedResourceControlV1(original,"profile:workspace-selection-churn",0);
  let calls=0,escaped:(()=>string)|undefined;
  try{
   const oracle=database.query<{changed:number;attempts:number},[string,string,number]>("select length(cast(?1 as blob)) != length(cast(?2 as blob)) changed,case when ?1=?2 or length(cast(?2 as blob))>?3 then 1 else 2 end attempts").get(before,after,corpus.workspaceSelectionChurn.maximumManifestBytes)!;
   expect(oracle).toEqual({changed:Number(row.extentChanged),attempts:row.expected==="retry"?2:1});
   writeFileSync(manifest,before);
   const selection=withCargoWorkspaceSelectionV1(root,"Cargo.toml",control,async view=>{
    calls++;
    if(calls===1)writeFileSync(manifest,after);
    const read=view.workspaceManifestText,captured=read(),expected=calls===1?before:after;
    if(escaped)expect(escaped).toThrow("original-cargo-workspace-selection-released");
    escaped=read;
    expect(captured).toBe(expected);
    expect<unknown>(TOML.parse(captured)).toEqual(Bun.TOML.parse(expected));
    expect(view.inputs.find(input=>input.path===view.scope.manifest)).toEqual({path:"Cargo.toml",bytes:Buffer.byteLength(captured),digest:createHash("sha256").update(captured).digest("hex")});
    if(row.expected==="retry")await view.recheck();
    return calls;
   });
   if(row.expected==="retry")expect(await selection).toBe(2);
   else await expect(selection).rejects.toMatchObject({key:"process.source.read-bytes-exceeded"});
   expect(calls).toBe(oracle.attempts);
   expect(await withIssuedResourceOperationV1(control,async()=>calls)).toBe(oracle.attempts);
   expect(escaped).toThrow("original-cargo-workspace-selection-released");
  }finally{database.close();rmSync(root,{recursive:true,force:true});}
 }
});

/** 🪢️ A peer edit of the workspace manifest that leaves the selection, profiles and metadata unchanged never kills a running build; one that changes them still retries on a new snapshot. */
registerBuildTestLawV1("neutral consumed Cargo workspace selection keeps the captured snapshot across an unrelated live edit","sdk-fence",async original=>{
 const {withCargoWorkspaceSelectionV1}=await import("../../../../../🗂️workspaces/🦀️cargo/🟦️.ts"),sink=realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir());
 for(const row of corpus.workspaceSelectionTolerance.cases){
  const root=mkdtempSync(join(sink,"cpt-")),manifest=join(root,"Cargo.toml"),built=(row as{manifest?:string}).manifest??"Cargo.toml",control=createIssuedResourceControlV1(original,"profile:workspace-selection-tolerance",0),projection=(text:string)=>{const parsed=TOML.parse(text)as{profile?:unknown;workspace:{metadata?:unknown;members?:string[];exclude?:string[]}},directory=dirname(built),member=directory==="."?parsed.workspace.members??null:(parsed.workspace.members??[]).includes(directory)&&!(parsed.workspace.exclude??[]).includes(directory);return JSON.stringify([parsed.profile??null,parsed.workspace.metadata??null,member]);};
  let calls=0;
  try{
   writeFileSync(manifest,row.before);
   for(const file of(row as{files?:{path:string;text:string}[]}).files??[]){mkdirSync(dirname(join(root,file.path)),{recursive:true});writeFileSync(join(root,file.path),file.text);}
   const written=await withCargoWorkspaceSelectionV1(root,built,control,async view=>{
    calls++;
    if(calls===1)writeFileSync(manifest,row.after);
    expect(view.workspaceManifestText()).toBe(calls===1?row.before:row.after);
    await view.recheck();
    expect(view.workspaceManifestText()).toBe(calls===1?row.before:row.after);
    return calls;
   });
   expect(written).toBe(projection(row.before)===projection(row.after)?1:2);
   expect(row.expected).toBe(written===1?"continue":"retry");
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

/** 🔍️ Effective profile observations match every exact selector and refuse hidden package or host changes. */
test("neutral consumed Cargo profile verifies the complete effective selector table",async()=>{
 const api=await import("../../🟦️.ts"),verify=Reflect.get(api,"verifyCargoProfileConfigurationV1");expect(typeof verify).toBe("function");if(typeof verify!=="function")throw Error("Actual effective consumed profile verifier required");
 for(const row of corpus.rendering){const rendered=api.renderCargoProfileConfigurationV1(row.request,"Cargo.toml","repository"),configuration=TOML.parse(rendered.selectors.join("\n"));expect(Bun.TOML.parse(rendered.selectors.join("\n"))).toEqual(configuration);expect(()=>verify(rendered,configuration)).not.toThrow();const changed=structuredClone(configuration)as{profile:Record<string,Record<string,unknown>>};changed.profile[row.request.mode]!["unowned-field"]=true;expect(()=>verify(rendered,changed)).toThrow();const foreign=structuredClone(configuration)as{profile:Record<string,Record<string,unknown>>};foreign.profile[row.request.mode]!["package"]={unobserved:{"opt-level":3}};expect(()=>verify(rendered,foreign)).toThrow();const missing=structuredClone(configuration)as{profile:Record<string,Record<string,unknown>>};delete missing.profile[row.request.mode]!["codegen-units"];expect(()=>verify(rendered,missing)).toThrow();}
});

/** 🦑️ Only actual controlled workspace Source selects repository membership; caller DATA supplies finite producer intent. */
test("neutral consumed Cargo intent cannot assert workspace membership or Original mode",async()=>{
 const api=await import("../../🟦️.ts"),schema=(await import("../../🧬️schema/🔣️.json")).default,validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/Consumption"}),database=new Database(":memory:");try{for(const row of corpus.consumption){expect(validate(row.request)).toBe(row.accept);if(row.accept)expect(JSON.stringify(api.readCargoProfileConsumptionV1(row.request))).toBe(JSON.stringify(row.request));else expect(()=>api.readCargoProfileConsumptionV1(row.request)).toThrow();const oracle=database.query("select case json_extract(?1,'$.kind') when 'resolution' then (select count(*)=1 from json_each(?1)) when 'compiler' then json_extract(?1,'$.producer') in ('artifact','descriptor-emitter','wasm-component','browser-canvas','browser-module') and json_extract(?1,'$.operation') in ('build','check','test','doc','run','bench','clippy','rustc','rustdoc') and (select count(*)=3 and sum(key in ('kind','producer','operation'))=3 from json_each(?1)) else 0 end admitted").get(JSON.stringify(row.request))as{admitted:number};expect(Boolean(oracle.admitted)).toBe(row.accept);}}finally{database.close();}
});

/** 🪜️ Inline profile selectors stay in the Cargo receiver before opaque program arguments. */
test("neutral consumed Cargo selectors reach generated compiler steps before the program delimiter",async()=>{
 const api=await import("../../🟦️.ts"),append=Reflect.get(api,"appendCargoProfileSelectorsV1");expect(typeof append).toBe("function");if(typeof append!=="function")throw Error("Actual bounded selector insertion required");const rendered=api.renderCargoProfileConfigurationV1(corpus.rendering[0]!.request,"Cargo.toml","repository");for(const row of corpus.argumentInsertion){const actual=append(row.input,rendered)as readonly string[],pairs=rendered.selectors.map(value=>"--config="+value);expect(actual).toEqual([...row.head,...pairs,...row.tail]);expect(Object.isFrozen(actual)).toBe(true);expect(actual.length).toBeLessThanOrEqual(512);}
});

/** 🕸️ The pinned custom-profile parser keeps optimizer metadata selection identical across the mode rename. */
test("neutral consumed Cargo wasm-pack forwards exact two-intent custom profiles",async()=>{
 const api=await import("@semio-tech/process/wasm-build"),invoke=Reflect.get(api,"wasmBuildArguments"),database=new Database(":memory:");if(typeof invoke!=="function")throw Error("Actual WASM profile argument owner required");try{for(const row of corpus.wasmInvocation){const actual=Reflect.apply(invoke,undefined,[row.mode]);expect(actual).toEqual({pack:row.pack,cargo:row.cargo});expect(database.query("select json_extract(?1,'$.pack[0]')='--profile' and json_extract(?1,'$.cargo[0]')='--profile' and json_extract(?1,'$.pack[1]')=?2 and json_extract(?1,'$.cargo[1]')=?2 admitted").get(JSON.stringify(actual),row.mode)).toEqual({admitted:1});}for(const mode of["dev","host-tool","wasm-prototype","wasm-release","unknown"])expect(()=>Reflect.apply(invoke,undefined,[mode])).toThrow();}finally{database.close();}
});

/** 🎯️ Actual selected target determines generic artifact role without another public compiler mode. */
test("neutral consumed Cargo artifact roles close actual host and WASM targets",async()=>{
 const api=await import("../../🟦️.ts"),database=new Database(":memory:");try{for(const row of corpus.targetRoles){const request={version:1,mode:"prototype",producer:row.producer,target:row.target,operation:"build"},oracle=database.query("select case when ?1='artifact' then case ?2 when 'aarch64-apple-darwin' then 'native' when 'wasm32-wasip2' then 'component' when 'wasm32-unknown-unknown' then 'browser' end when ?1='descriptor-emitter' and ?2 not like 'wasm%' then 'descriptor' when ?1='browser-canvas' and ?2='wasm32-unknown-unknown' then 'browser' end role").get(row.producer,row.target);expect(JSON.stringify(oracle)).toBe(JSON.stringify({role:row.role}));if(row.role===null)expect(()=>api.planCargoProfilePolicyV1(request,{owner:"Cargo.toml",kind:"repository"})).toThrow();else{const plan=api.planCargoProfilePolicyV1(request,{owner:"Cargo.toml",kind:"repository"});expect(String(plan.role)).toBe(row.role);expect(plan.packageOverrides.some(value=>value.origin==="wasm")).toBe(row.role!=="native");}}}finally{database.close();}
});


/** ⏺️ Neutral capture admits only the exact selected profile, independent of compiler target. */
test("neutral consumed Cargo artifact capture rejects every retired profile alias",async()=>{
 const api=await import("@semio-tech/process/native-build"),modes=await import("@semio-tech/process/build-mode"),database=new Database(":memory:");try{for(const row of corpus.artifactProfileAdmission){const oracle=database.query("select ?1=?2 admitted").get(row.mode,row.profile);expect(oracle).toEqual({admitted:Number(row.accept)});const invoke=()=>api.cargoArtifactArgumentsV1(["build","--profile",row.profile],{mode:modes.readBuildMode(row.mode),compilerConfiguration:undefined,buildDirectory:"/paid/build"});if(row.accept)expect(invoke().slice(0,3)).toEqual(["build","--profile",row.mode]);else expect(invoke).toThrow();expect(modes.buildModePolicy(modes.readBuildMode(row.mode))).not.toHaveProperty("wasmProfile");}}finally{database.close();}
});

/** 📕️ Every selected repository workspace retains its constraints solely in the canonical consumed owner. */
test("neutral consumed Cargo policy closes every actual authored workspace profile table",()=>{
 const database=new Database(":memory:");try{database.exec("create table owners(path text primary key,profiles integer)");for(const row of corpus.owners){const text=readFileSync(join(repositoryRootV1,row.manifest),"utf8"),actual=Bun.TOML.parse(text);expect(actual).toEqual(TOML.parse(text));const profiles=Reflect.get(actual,"profile");database.query("insert into owners values(?,?)").run(row.manifest,profiles===undefined?0:Object.keys(profiles).length);}expect(database.query("select count(*) owners,sum(profiles) profiles from owners").get()).toEqual({owners:corpus.owners.length,profiles:0});}finally{database.close();}
});

/** 📥️ Actual native planning and capture must execute inside the final issued compiler-input continuation. */
test("neutral consumed Cargo actual native producers retain the final compiler input port",()=>{
 const database=new Database(":memory:");try{for(const row of corpus.compilerPortOwners){const source=ts.createSourceFile(row.path,readFileSync(join(repositoryRootV1,row.path),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===row.function);if(!owner)throw Error("Actual compiler owner function required");let found=0;const walk=(node:ts.Node)=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text===row.call)found++;ts.forEachChild(node,walk);};walk(owner);expect(database.query("select ?1>0 retained").get(found),row.path).toEqual({retained:1});}}finally{database.close();}
});

/** 🚪️ Actual issued callers cannot turn an unknown producer DATA field into store or compiler admission. */
registerBuildTestLawV1("neutral consumed Cargo producer intent refuses before physical store entry","sdk-fence",async original=>{
 const{buildRepositoryCargoArtifacts}=await import("../../../../../⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts"),{repositoryCargoNetworkV1}=await import("../../../../../🏃️process/🦀️cargo/📥️dependencies/🟦️.ts"),root=repositoryRootV1,control=createIssuedResourceControlV1(original,"profile:producer-refusal",0);let entered=false;for(const producer of[undefined,"host-tool","foreign"]){const options={invocation:original,producer,network:repositoryCargoNetworkV1(original,root),control,consume:async()=>{entered=true;throw Error("Refused producer cannot admit a consumer");}};await expect(Reflect.apply(buildRepositoryCargoArtifacts,undefined,[join(root,"Cargo.toml"),[],root,options])).rejects.toThrow();}expect(entered).toBe(false);
});

/** 📍️ One exact configuration and writer tuple stays stable across repeated neutral compiler planning. */
test("neutral consumed Cargo writer selectors are exact unique coordinates",async()=>{
 const{cargoConfigurationArgumentsV1}=await import("@semio-tech/process/native-build"),database=new Database(":memory:");try{for(const row of corpus.writerSelectors){const invoke=()=>cargoConfigurationArgumentsV1(row.args,"/repo/.cargo/config.toml","/paid/build");if(!row.accept){expect(invoke).toThrow();continue;}const actual=invoke();expect(actual).toEqual(["build","--config","/repo/.cargo/config.toml","--config",'build.build-dir="/paid/build"']);expect(database.query("select count(*) count from json_each(?1) where value=?2").get(JSON.stringify(actual),'build.build-dir="/paid/build"')).toEqual({count:1});expect(cargoConfigurationArgumentsV1(actual,"/repo/.cargo/config.toml","/paid/build")).toEqual(actual);}}finally{database.close();}
});

/** 🎭️ Production actor expectations recompute full consumed arguments, preserving distinct pass and emitter owners. */
test("neutral consumed Cargo actor witnesses require the full actual compiler tuple",async()=>{
 const path=join(repositoryRootV1,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔎️verification/🎭️actor/🟦️.ts"),api={runtimeActorCargoArgumentsV1},requestSchema=JSON.parse(readFileSync(join(dirname(path),"🧬️schema/🔣️.json"),"utf8")),database=new Database(":memory:");expect(typeof api.runtimeActorCargoArgumentsV1).toBe("function");try{for(const row of corpus.actorArguments){expect(new Ajv({strict:true}).validate(requestSchema,row)).toBe(true);const request={...row,root:resolve(row.root),packageManifest:resolve(row.packageManifest),buildDirectory:resolve(row.buildDirectory)},actual=api.runtimeActorCargoArgumentsV1(request) as readonly string[],configuration=actual.flatMap((value,index)=>value==="--config"?[actual[index+1]!]:value.startsWith("--config=")?[value.slice(9)]:[]),profiles=configuration.filter(value=>value.startsWith("profile.")),table=TOML.parse(profiles.join("\n")) as {profile:Record<string,Record<string,unknown>>};expect(Bun.TOML.parse(profiles.join("\n"))).toEqual(table);expect(table.profile.release?.lto).toBe(row.kind==="component"?"thin":false);expect(database.query("select sum(value='--config' or value like '--config=%') configurations,sum(value='--profile') profiles from json_each(?1)").get(JSON.stringify(actual))).toEqual({configurations:profiles.length+2,profiles:1});expect(actual).not.toContain("wasm-release");expect(actual).not.toContain("host-tool");expect(actual[0]).toBe("build");expect(actual).toContain("--locked");if((row as {kind?:string}).kind==="descriptor-emitter")expect(actual).toContain("--message-format=json-render-diagnostics");else expect(actual).not.toContain("--message-format=json-render-diagnostics");expect(Object.isFrozen(actual)).toBe(true);expect(()=>api.runtimeActorCargoArgumentsV1({...row,mode:"prototype"})).toThrow();expect(()=>api.runtimeActorCargoArgumentsV1({...row,buildDirectory:"relative"})).toThrow();}}finally{database.close();}
});

/** 🌉️ Isolated bridges do not keep a redundant local selector outside canonical consumption. */
test("neutral consumed Cargo isolated bridges retire redundant profile declarations",()=>{
 const database=new Database(":memory:");try{database.exec("create table sources(path text primary key,profiles integer)");for(const path of corpus.isolatedProfileSources){const text=readFileSync(join(repositoryRootV1,path),"utf8"),actual=Bun.TOML.parse(text);expect(actual).toEqual(TOML.parse(text));database.query("insert into sources values(?,?)").run(path,Object.keys(Reflect.get(actual,"profile")??{}).length);}expect(database.query("select sum(profiles) profiles from sources").get()).toEqual({profiles:0});}finally{database.close();}
});

/** 🧪️ A nextest invocation keeps its own profile option (the test level) and carries the consumed mode in its Cargo profile option. */
test("neutral consumed Cargo nextest profiles keep the test level and narrow only the cargo profile",async()=>{
 const api=await import("../../🟦️.ts"),invoke=Reflect.get(api,"cargoProfileInvocationArgumentsV1");expect(typeof invoke).toBe("function");if(typeof invoke!=="function")throw Error("Actual native Cargo mode normalization required");
 for(const row of corpus.nextestModeFlags){expect(new Ajv({strict:true}).validate(profileSchema.definitions.NextestModeFlagCase,row)).toBe(true);const rendered=api.renderCargoProfileConfigurationV1({version:1,mode:row.mode,target:"wasm32-wasip2",producer:"artifact",operation:"build"},"Cargo.toml","repository"),execute=()=>invoke(row.args,rendered)as readonly string[];if(!row.accept){expect(execute).toThrow();continue;}const actual=execute();expect(actual.slice(0,row.head.length)).toEqual(row.head);expect(actual).not.toContain("--release");const end=actual.indexOf("--"),head=end<0?actual:actual.slice(0,end),options={profile:{type:"string" as const,multiple:true},"cargo-profile":{type:"string" as const,multiple:true}},oracle=(args:readonly string[])=>parseArgs({args:[...args],options,allowPositionals:true,strict:false}).values;expect(oracle(head).profile).toEqual(oracle(row.head).profile);expect(oracle(head)["cargo-profile"]).toEqual(oracle(row.head)["cargo-profile"]);const tail=Reflect.get(row,"tail") as string[]|undefined;if(tail)expect(actual.slice(end)).toEqual(tail);}
});

/** 🦀️ Native Cargo release syntax narrows to the actual Original intent, without a retired profile alias. */
test("neutral consumed Cargo native release flags normalize only matching intent",async()=>{
 const api=await import("../../🟦️.ts"),invoke=Reflect.get(api,"cargoProfileInvocationArgumentsV1"),database=new Database(":memory:");expect(typeof invoke).toBe("function");if(typeof invoke!=="function")throw Error("Actual native Cargo mode normalization required");try{for(const row of corpus.standardModeFlags){const rendered=api.renderCargoProfileConfigurationV1({version:1,mode:row.mode,target:"wasm32-wasip2",producer:"artifact",operation:"build"},"Cargo.toml","repository"),execute=()=>invoke(row.args,rendered)as readonly string[];if(!row.accept){expect(execute).toThrow();continue;}const actual=execute();expect(actual.slice(0,row.head.length)).toEqual(row.head);expect(actual).not.toContain("--release");expect(database.query("select count(*) profiles from json_each(?1) where value='--profile'").get(JSON.stringify(actual))).toEqual({profiles:1});}}finally{database.close();}
});

/** 🛟️ A live private recheck cap records its refusal in the same canonical accepted-operation ledger. */
test("neutral consumed Cargo recheck capacity refuses through its actual issued owner",()=>{
 const database=new Database(":memory:");try{for(const row of corpus.recheckCapacityOwners){const tree=ts.createSourceFile(row.path,readFileSync(join(repositoryRootV1,row.path),"utf8"),ts.ScriptTarget.Latest,true),owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===row.function);if(!owner)throw Error("Actual recheck owner required");let branches=0,enrolled=0;const walk=(node:ts.Node)=>{if(ts.isIfStatement(node)&&node.expression.getText(tree).includes("maximumPending")){branches++;const visit=(part:ts.Node)=>{if(ts.isCallExpression(part)&&ts.isIdentifier(part.expression)&&part.expression.text==="withIssuedResourceOperationV1")enrolled++;ts.forEachChild(part,visit);};visit(node.thenStatement);}ts.forEachChild(node,walk);};walk(owner);expect(database.query("select ?1>0 and ?2>=?1 recorded").get(branches,enrolled),row.path).toEqual({recorded:1});}}finally{database.close();}
});

/** 🧲️ Each concrete producer closes its role DATA before a store or compiler effect can start. */
test("neutral consumed Cargo native and WASM package entries reject foreign producer roles",async()=>{
 const api=await import("../../🟦️.ts"),schema=(await import("../../🧬️schema/🔣️.json")).default,database=new Database(":memory:");try{for(const row of corpus.entryProducers){const invoke=Reflect.get(api,row.entry==="NativeArtifactProducer"?"nativeArtifactCargoConsumptionV1":"wasmPackageCargoConsumptionV1");expect(typeof invoke).toBe("function");if(typeof invoke!=="function")throw Error("Actual entry role admission required");expect(new Ajv({strict:true}).validate(row.entry==="NativeArtifactProducer"?schema.definitions.NativeArtifactProducer:schema.definitions.WasmPackageProducer,row.producer)).toBe(row.accept);expect(database.query("select case ?1 when 'NativeArtifactProducer' then ?2 in ('artifact','descriptor-emitter') else ?2 in ('browser-canvas','browser-module') end admitted").get(row.entry,row.producer)).toEqual({admitted:Number(row.accept)});if(row.accept)expect(JSON.stringify(invoke(row.producer))).toBe(JSON.stringify({kind:"compiler",producer:row.producer,operation:"build"}));else expect(()=>invoke(row.producer)).toThrow();}}finally{database.close();}
});

/** 🏭️ Production plan intent is carried by the authenticated caller before any workspace discovery. */
test("neutral consumed Cargo production plans require explicit carried mode",()=>{
 const path="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts",tree=ts.createSourceFile(path,readFileSync(join(repositoryRootV1,path),"utf8"),ts.ScriptTarget.Latest,true),database=new Database(":memory:");try{for(const row of corpus.explicitPlanModes){const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===row.function);if(!owner||!ts.isFunctionDeclaration(owner)||!owner.body)throw Error("Actual plan owner required");const mode=owner.parameters[row.modeIndex];expect(mode?.name.getText(tree)).toBe("mode");expect(mode?.questionToken).toBeUndefined();expect(mode?.initializer).toBeUndefined();expect(database.query("select instr(?1,'readBuildMode(process.env.SEMIO_BUILD_MODE)')=0 explicit").get(owner.body.getText(tree))).toEqual({explicit:1});}const pipeline=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="nativeBuildPipelinePlanV1");if(!pipeline)throw Error("Actual pipeline owner required");let bound=false;const visit=(node:ts.Node)=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="componentPassPlanV1")bound=node.arguments[2]?.getText(tree)==="mode";ts.forEachChild(node,visit);};visit(pipeline);expect(bound).toBe(true);}finally{database.close();}
});

/** 🧫️ Current native and cache corpora describe the same two actual compiler intents. */
test("neutral consumed Cargo current native and cache fixture modes match actual owners",async()=>{
 const api=await import("@semio-tech/process/wasm-build"),database=new Database(":memory:");try{for(const path of corpus.currentModeFixtures){const value=JSON.parse(readFileSync(join(repositoryRootV1,path),"utf8"));expect(database.query("select count(*) count from json_each(?1,'$.modes') where json_extract(value,'$.wasmProfile') is not null").get(JSON.stringify(value))).toEqual({count:0});}const value=JSON.parse(readFileSync(join(repositoryRootV1,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🧪️tests/🧫️fixtures/nx-contract/🔣️.json"),"utf8"));expect(value.wasmProfiles.map((row:{profile:string})=>row.profile)).toEqual(["prototype","release"]);for(const row of value.wasmProfiles)expect(api.wasmBuildArguments(row.profile)).toEqual({pack:row.pack,cargo:row.cargo});}finally{database.close();}
});

/** 📦️ Existing native selector fixtures retain exact refusal and canonical argv after the issued-view cut. */
test("neutral consumed Cargo existing native selector corpus matches exact writer admission",async()=>{
 const {cargoConfigurationArgumentsV1}=await import("@semio-tech/process/native-build"),value=JSON.parse(readFileSync(join(repositoryRootV1,corpus.currentModeFixtures[0]!),"utf8"));for(const row of value.compilerStorageArguments){const run=()=>cargoConfigurationArgumentsV1(row.input,row.configuration??undefined,row.buildDirectory);if(row.accept===false)expect(run).toThrow();else expect(run()).toEqual(row.expected);}
});

test("profile ingress reads the exact set of Cargo package selections",async()=>{
 const {selectedCargoProfileCompositionsV1}=await import("../../🟦️.ts");
 for(const row of corpus.compositionSelection){
  expect(selectedCargoProfileCompositionsV1(row.args)??null).toEqual(row.selected);
  if(row.selected){
   const {values}=parseArgs({args:row.args,options:{package:{type:"string",short:"p",multiple:true}},allowPositionals:true});
   expect([...new Set(values.package)].sort()).toEqual(row.selected);
  }
 }
});
