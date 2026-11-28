import {expect,test} from "bun:test";
import {testPythonV1} from "../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {join,resolve,win32,posix} from "node:path";
import * as storagePathPort from "../m112.ts";
import {mkdtempSync,mkdirSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {tmpdir} from "node:os";
import {spawnSync} from "node:child_process";
import ts from "typescript";
import {parse} from "@iarna/toml";
import componentSchema from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/🧬️schema/🔣️.json";const schema=componentSchema.definitions.StorageLayout;
import fixture from "../m114.json";
import catalogue from "../m74.json";
import {bazelCacheLayoutV1,bazelCacheFlagsV1,bazelDiskCacheMaximumBytesV1,bazelServerBaseV1,requireBazelHostPathsV1} from "../m112.ts";
import {canonicalArchitectureEnvironment} from "../../../../../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🌿️environment/🟦️.ts";
import{existsSync as existsRootV1}from"node:fs";import{dirname as dirnameRootV1,join as joinRootV1}from"node:path";
const repositoryRootV1=(()=>{let directory="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/💾️storage/🧪️tests";while(!existsRootV1(joinRootV1(directory,"MODULE.bazel"))&&dirnameRootV1(directory)!==directory)directory=dirnameRootV1(directory);return directory;})();

test("every Bazel generated writer selects an authored finite partition against an independent SQL oracle",()=>{
 const roots={tools:resolve(fixture.roots.tools),dependencies:resolve(fixture.roots.dependencies),products:resolve(fixture.roots.products)},layout=bazelCacheLayoutV1(roots),validate=new Ajv({strict:true}).compile(schema),database=new Database(":memory:");
 expect(validate(layout),JSON.stringify(validate.errors)).toBe(true);
 try{database.exec("CREATE TABLE roots(partition TEXT PRIMARY KEY,path TEXT)");for(const[key,value]of Object.entries(roots))database.query("INSERT INTO roots VALUES(?1,?2)").run(key,value.replaceAll("\\","/"));for(const row of fixture.paths){const oracle=database.query("SELECT path||'/'||?2 AS path FROM roots WHERE partition=?1").get(row.partition,row.suffix) as {path:string};expect(layout[row.name as keyof typeof layout].toString().replaceAll("\\","/")).toBe(oracle.path);}}
 finally{database.close();}
 expect(()=>bazelCacheLayoutV1({...roots,tools:"relative"})).toThrow("Absolute");expect(()=>bazelCacheLayoutV1({...roots,products:"/"+"x".repeat(256)})).toThrow("256");
});


test("the Bazel catalog owner projects native Windows startup paths without 8.3 aliases",()=>{
 const source=readFileSync(new URL("file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts"),"utf8");
 const tree=ts.createSourceFile("bazel.ts",source,ts.ScriptTarget.Latest,true);
 const owner=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="prepareBazelModulesV1");
 if(!owner||!ts.isFunctionDeclaration(owner)||!owner.body)throw Error("Actual Bazel catalog owner required");
 const inputs=owner.body.statements.find(node=>ts.isVariableStatement(node)&&node.getText(tree).includes("offline=environment.CARGO_NET_OFFLINE"));
 if(!inputs)throw Error("Actual Bazel catalog paths required");
 const plan=ts.transpileModule(inputs.getText(tree),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
 const db=new Database(":memory:"),validate=new Ajv({strict:true}).compile(componentSchema.definitions.ModuleCatalogCase);
 try{for(const row of fixture.moduleCatalogPaths){
  expect(validate(row)).toBe(true);
  const path=row.platform==="win32"?win32:posix;
  const bindings={join:path.join,process:{platform:row.platform,arch:"x64"},root:row.root,invocation:{},storage:{paths:{modules:row.root},dependencies:{environment:{}}},issueBuildTaskEnvironmentV1:()=>({}),hash:()=>row.identity,BAZEL_VERSION:"8.4.2",BAZEL_MODULE:"module",bazelModuleCatalogPathsV1:storagePathPort.bazelModuleCatalogPathsV1};
  const observed=new Function(...Object.keys(bindings),plan+";return {directory,workspace,repository,lockPath,receiptPath,blobs};")(...Object.values(bindings));
  const expected=db.query("with recursive pieces(i,name) as (select 1,substr(?1,1,8) union all select i+8,substr(?1,i+8,8) from pieces where i+8<=length(?1)) select case when ?2='win32' then group_concat(name,'/') else substr(?1,1,16) end as identity from pieces").get(row.identity,row.platform)as{identity:string};
  const directory=path.join(row.root,...expected.identity.split("/"));
  expect(observed).toEqual({directory,workspace:path.join(directory,row.workspace),repository:path.join(directory,row.repository),lockPath:path.join(directory,row.workspace,"MODULE.bazel.lock"),receiptPath:path.join(directory,"ready.json"),blobs:path.join(directory,row.repository,"content_addressable","sha256")});
  if(row.platform==="win32"){
   const projected=path.relative(row.root,observed.workspace).split(path.sep);
   expect(projected.every(component=>/^[a-z0-9]{1,8}$/u.test(component))).toBe(true);
   expect(projected.slice(0,-1).join("")).toBe(row.identity);
   const catalog=storagePathPort.bazelModuleCatalogPathsV1;
   const bytesAfterRoot=path.join(observed.blobs,row.identity,"file").length-row.root.length;
   const atLimit="C:\\"+"a".repeat(256-bytesAfterRoot-3);
   expect(path.join(catalog(atLimit,row.identity,"win32").blobs,row.identity,"file").length).toBe(256);
   expect(()=>catalog(atLimit+"a",row.identity,"win32")).toThrow("256 characters");
  }
 }
 }finally{db.close();}
});

test("native grants select the authored Cargo target against an independent TOML oracle",()=>{
 const root=repositoryRootV1,configuration=parse(readFileSync(join(root,".cargo/config.toml"),"utf8")) as {build:{"target-dir":string;"build-dir":string}};
 for(const row of fixture.cargoAuthority){const expected=resolve(root,row.target==="configuration"?configuration.build["target-dir"]:row.target),actual=canonicalArchitectureEnvironment(root,row.environment);expect(actual.CARGO_TARGET_DIR).toBe(expected);expect(actual.CARGO_BUILD_BUILD_DIR).toBe(resolve(root,configuration.build["build-dir"]));}
});

import{repositoryPartitionNeedsV1}from"../m38.ts";
const cachePolicy=componentSchema.definitions.CachePolicy.const,cache=fixture.cache,slot=fixture.cache.slots[0]!,layoutOf=()=>bazelCacheLayoutV1({tools:resolve(fixture.roots.tools),dependencies:resolve(fixture.roots.dependencies),products:resolve(fixture.roots.products)});

test("the disk cache bound is the authored share of the products budget against an independent SQL oracle",()=>{
 const budget={partitions:{products:repositoryPartitionNeedsV1().products}},database=new Database(":memory:");
 try{
  const row=database.query("SELECT ?1*?2/10000/1048576*1048576 AS bytes").get(budget.partitions.products.maximumLogicalBytes,cachePolicy.diskCache.productsShareBasisPoints) as {bytes:number};
  expect(bazelDiskCacheMaximumBytesV1()).toBe(row.bytes);expect(bazelDiskCacheMaximumBytesV1(cache.productsMaximumLogicalBytes)).toBe(cache.diskCacheMaximumBytes);
  expect(row.bytes).toBeLessThan(budget.partitions.products.maximumLogicalBytes);expect(row.bytes%1048576).toBe(0);
 }finally{database.close();}
 expect(()=>bazelDiskCacheMaximumBytesV1(0)).toThrow("Finite");
});

test("generated Bazel cache flags agree with the fixture, the closed schema and an independent hash oracle",()=>{
 const layout=layoutOf(),validate=new Ajv({strict:true}).compile({definitions:{CacheFlags:componentSchema.definitions.CacheFlags},$ref:"#/definitions/CacheFlags"}),helperPath=join(layout.temporary,"remote-cache-credentials."+(process.platform==="win32"?"cmd":"sh"));
 for(const row of cache.slots)expect(bazelServerBaseV1(layout,row)).toBe(join(layout.server,row));
 expect(bazelServerBaseV1(layout,cache.slots[0]!)).not.toBe(bazelServerBaseV1(layout,cache.slots[1]!));
 for(const row of cache.refusedSlots)expect(()=>bazelServerBaseV1(layout,row),row).toThrow("Bazel session slot required");
 for(const row of cache.accepted){
  const options={environment:row.environment,skipCache:(row as {skipCache?:boolean}).skipCache,skipRemoteCache:(row as {skipRemoteCache?:boolean}).skipRemoteCache},flags=bazelCacheFlagsV1(layout,slot,options);
  expect(validate(flags),row.name+JSON.stringify(validate.errors)).toBe(true);
  expect(flags.command,row.name).toEqual(row.command.map(flag=>flag.replace("{actions}",layout.actions).replace("{helper}",helperPath)));expect(flags.remote,row.name).toBe(row.remote);expect(flags.startup).toEqual(["--output_base="+bazelServerBaseV1(layout,slot)]);
  expect<unknown>(flags.environment,row.name).toEqual(row.tokenEnvironment);expect(flags.helper?.path,row.name).toBe(row.helper?helperPath:undefined);
  expect(flags.command.some(flag=>flag.startsWith("--remote_cache=")),row.name).toBe(row.remote);
  expect(JSON.stringify(flags.command)+JSON.stringify(flags.helper??{}),row.name+" keeps the token out of flags and helper").not.toContain("tok-123");
 }
 for(const row of cache.refused)expect(()=>bazelCacheFlagsV1(layout,slot,{environment:row.environment}),row.name).toThrow(row.message);
 expect(bazelCacheFlagsV1(layout,slot,{environment:{PATH:"/usr/bin",HOME:"/home/x"}}).remote).toBe(false);
});

test("the repository .bazelrc carries exactly the authored static cache policy and no host paths",()=>{
 const text=readFileSync(join(repositoryRootV1,".bazelrc"),"utf8"),lines=text.split(/\r?\n/u).filter(Boolean),database=new Database(":memory:");
 try{
  const idle=cachePolicy.diskCache.garbageCollectionIdleDelaySeconds,age=cachePolicy.diskCache.garbageCollectionMaximumAgeDays,repositoryAge=cachePolicy.repositoryContents.garbageCollectionMaximumAgeDays,
   rows=database.query("SELECT printf('build --experimental_disk_cache_gc_idle_delay=%ds',?1) AS line UNION ALL SELECT printf('build --experimental_disk_cache_gc_max_age=%dd',?2) UNION ALL SELECT printf('build --repo_contents_cache_gc_max_age=%dd',?3)").all(idle,age,repositoryAge) as {line:string}[];
  expect(rows.map(row=>row.line)).toEqual(cache.bazelrc);for(const line of cache.bazelrc)expect(lines).toContain(line);expect(text,"remote cache flags come only from the neutral contract").not.toMatch(/remote_/u);
 }finally{database.close();}
 for(const line of lines){expect(line).toMatch(/^(common|build) --[a-z_]+(=\S+)?$/u);expect(line).not.toMatch(/--(disk_cache|output_base|output_user_root|repository_cache|remote_cache)=/u);expect(line).not.toMatch(/=(\/|[A-Za-z]:[\\/]|~)/u);expect(line).not.toContain("symlink_prefix");expect(line).not.toContain("/Users/");}
 expect(cachePolicy.diskCache.garbageCollectionIdleDelaySeconds+cachePolicy.diskCache.garbageCollectionWindowSeconds).toBeLessThanOrEqual(componentSchema.definitions.Policy.const.serverIdleSeconds);
 expect(cache.serverIdleSeconds).toBe(componentSchema.definitions.Policy.const.serverIdleSeconds);
});

test.skipIf(!process.env.SEMIO_TEST_BAZEL_BINARY)("the provisioned Bazel binary accepts every generated and static cache flag",()=>{
 const binary=process.env.SEMIO_TEST_BAZEL_BINARY!,directory=mkdtempSync(join(tmpdir(),"bazel-flags-")),workspace=join(directory,"workspace"),layout=bazelCacheLayoutV1({tools:join(directory,"tools"),dependencies:join(directory,"dependencies"),products:join(directory,"products")});
 try{
  mkdirSync(workspace);writeFileSync(join(workspace,"MODULE.bazel"),'module(name="flags")\n');writeFileSync(join(workspace,"BUILD.bazel"),'genrule(name="x",outs=["x.txt"],cmd="echo x > $@")\n');
  for(const row of cache.accepted){
   const flags=bazelCacheFlagsV1(layout,slot,{environment:row.environment,skipCache:(row as {skipCache?:boolean}).skipCache});if(flags.helper){if(process.platform==="win32")continue;mkdirSync(layout.temporary,{recursive:true});writeFileSync(flags.helper.path,flags.helper.content,{mode:flags.helper.mode});}
   const result=spawnSync(binary,["--batch",`--output_user_root=${join(directory,"root")}`,`--install_base=${join(directory,"install")}`,...flags.startup,"--nosystem_rc","--nohome_rc","--noworkspace_rc",`--bazelrc=${join(repositoryRootV1,".bazelrc")}`,"build","--nobuild","--lockfile_mode=off","--incompatible_autoload_externally=",...flags.command,"//:x"],{cwd:workspace,encoding:"utf8",timeout:240000});
   expect(result.status,row.name+"\n"+result.stderr).toBe(0);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
},600000);

test("Bazel host paths must be ASCII on macOS (install, outputs, server) and on Linux (install), against an independent Python regex",()=>{
 const policy=componentSchema.definitions.HostPaths.const,python=testPythonV1();
 expect(new Ajv({strict:true}).compile(componentSchema.definitions.HostPathPolicy)(policy)).toBe(true);expect(Object.keys(policy.platforms)).toEqual(["darwin","linux"]);
 for(const row of fixture.hostPaths){
  const check=()=>requireBazelHostPathsV1(row.platform,{...row.layout,modules:"/m"});
  if(row.accepted)expect(check,row.name).not.toThrow();else expect(check,row.name).toThrow(`ASCII Bazel host path required on ${row.platform}`);
 }
 if(python){
  const rules=policy.platforms as Record<string,{pattern:string;guarded?:string[]}>,rows=fixture.hostPaths.filter(row=>row.platform in rules),result=Bun.spawnSync([python,"-I","-c","import json,re,sys\nrules,rows=json.loads(sys.stdin.read())\nprint(json.dumps([all(re.fullmatch(rules[name],path) is not None for path in paths) for name,paths in rows]))"],{stdin:new TextEncoder().encode(JSON.stringify([Object.fromEntries(Object.entries(rules).map(([name,rule])=>[name,rule.pattern])),rows.map(row=>[row.platform,(rules[row.platform]!.guarded??policy.guarded).map(key=>(row.layout as Record<string,string>)[key])])])),stdout:"pipe",stderr:"pipe"});
  expect(result.exitCode,result.stderr.toString()).toBe(0);expect(JSON.parse(result.stdout.toString())).toEqual(rows.map(row=>row.accepted));
 }
 const roots={tools:resolve(fixture.roots.tools),dependencies:resolve(fixture.roots.dependencies),products:resolve(fixture.roots.products)},emoji={...roots,tools:join(roots.tools,"\u{1F9F0}\uFE0F")};
 if(process.platform==="darwin"||process.platform==="linux")expect(()=>bazelCacheLayoutV1(emoji)).toThrow("ASCII Bazel host path required");else expect(bazelCacheLayoutV1(emoji).install).toContain("\u{1F9F0}");
 const emojiProducts={...roots,products:join(roots.products,"\u{1F9F0}\uFE0F")};
 expect(policy.guarded).toEqual(["install","outputs","server"]);
 if(process.platform==="darwin")expect(()=>bazelCacheLayoutV1(emojiProducts)).toThrow("ASCII Bazel host path required on darwin: outputs");else expect(bazelServerBaseV1(bazelCacheLayoutV1(emojiProducts),"s0")).toContain("\u{1F9F0}");
});

test("the production Bazel layout names an ASCII output base and the rc never overrides the sandbox strategy",()=>{
 const layout=bazelCacheLayoutV1(fixture.sandbox.roots),flags=bazelCacheFlagsV1(layout,slot,{environment:{}}),base=flags.startup.find(flag=>flag.startsWith("--output_base="))!.slice("--output_base=".length),rc=readFileSync("/Users/ueli/Documents/semio/.bazelrc","utf8"),pattern=new RegExp(componentSchema.definitions.HostPaths.const.platforms.darwin.pattern);
 expect(base.startsWith(layout.server+"/")).toBe(true);expect(pattern.test(base)).toBe(true);
 expect(flags.command.some(flag=>flag.startsWith("--sandbox_")||flag.startsWith("--spawn_strategy")||flag.startsWith("--strategy"))).toBe(false);
 for(const name of fixture.sandbox.forbiddenRcFlags)expect(rc,name).not.toMatch(new RegExp(`(^|\\s)--(no)?${name}\\b`,"m"));
});

test.skipIf(!process.env.SEMIO_TEST_BAZEL_BINARY||process.platform!=="darwin")("the real macOS Bazel crashes on a non-ASCII install base and its sandbox profile double-encodes a non-ASCII output base, which the host sandbox refuses or (macOS 27) leaves unconfined, so only an ASCII output base runs sandboxed as declared",()=>{
 const binary=process.env.SEMIO_TEST_BAZEL_BINARY!,base=mkdtempSync(join(repositoryRootV1,".bazel-sandbox-")),directory=join(base,"d"),workspace=join(directory,"workspace"),environment={...process.env,LANG:"en_US.UTF-8",LC_ALL:"en_US.UTF-8"},common=["--nosystem_rc","--nohome_rc","--max_idle_secs=30"],emoji=(name:string)=>join(directory,"\u{1F9F0}\uFE0F"+name),asciiInstall=join(directory,"install"),run=(startup:string[],command:string[])=>spawnSync(binary,[...common,...startup,...command],{cwd:workspace,encoding:"utf8",timeout:300000,env:environment}),sandboxed=["build","--lockfile_mode=off","--spawn_strategy=sandboxed","--sandbox_debug","--execution_log_json_file="+join(directory,"log.json"),"//:x"];
 try{
  expect(repositoryRootV1).toMatch(new RegExp(componentSchema.definitions.HostPaths.const.platforms.darwin.pattern));
  mkdirSync(workspace,{recursive:true});writeFileSync(join(workspace,"MODULE.bazel"),'module(name="ascii")\n');writeFileSync(join(workspace,"BUILD.bazel"),'genrule(name="x",outs=["\u{1F9F0}\uFE0F.txt"],cmd="echo x > $@")\n');
  const install=run([`--output_base=${join(directory,"base-a")}`,`--install_base=${emoji("install")}`],["info"]);expect(install.status).not.toBe(0);expect(install.stderr).toContain("Could not find or load main class");
  const ascii=run([`--output_base=${join(directory,"base-ascii")}`,`--install_base=${asciiInstall}`],sandboxed);expect(ascii.status,ascii.stderr).toBe(0);expect(readFileSync(join(directory,"log.json"),"utf8")).toContain(fixture.sandbox.expectedRunner);
  const emojiBase=emoji("base"),mangled=run([`--output_base=${emojiBase}`,`--install_base=${asciiInstall}`],sandboxed);if(mangled.status===0)expect(readFileSync(join(directory,"log.json"),"utf8")).toContain(fixture.sandbox.expectedRunner);else expect(mangled.stderr).toContain("Operation not permitted");
  const sandboxes=join(emojiBase,"sandbox/darwin-sandbox"),profile=readFileSync(join(sandboxes,readdirSync(sandboxes)[0]!,"sandbox.sb"),"utf8"),encoded=Buffer.from(Buffer.from(emojiBase,"utf8").toString("latin1"),"utf8").toString("utf8");expect(profile).toContain(encoded);expect(profile).not.toContain(emojiBase);
 }finally{for(const name of ["base-ascii","\u{1F9F0}\uFE0Fbase"])spawnSync(binary,[...common,`--output_base=${join(directory,name)}`,`--install_base=${asciiInstall}`,"shutdown"],{cwd:workspace,timeout:120000});rmSync(base,{recursive:true,force:true});}
},900000);

const setupContract={type:"object",required:["opens","full","installSkipped"],additionalProperties:false,properties:{opens:{type:"array",uniqueItems:true,minItems:2,items:{enum:["tools","dependencies","products"]}},full:{type:"array",uniqueItems:true,minItems:3,items:{enum:["tools","dependencies","products"]}},installSkipped:{type:"array",uniqueItems:true,minItems:1,items:{type:"string"}}}};
test("tools setup bazel opens only the tools and dependencies partitions and never installs JavaScript or Nx, read by the TypeScript compiler and a text oracle",()=>{
 expect(new Ajv({strict:true}).validate(setupContract,fixture.setup)).toBe(true);
 const parse=(path:string)=>{const file=join("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/💾️storage/🧪️tests",path);return ts.createSourceFile(file,readFileSync(file,"utf8"),ts.ScriptTarget.Latest,true);},declaration=(file:ts.SourceFile,name:string)=>file.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text===name)!;
 const opened=(node:ts.Node)=>{const names:string[]=[],visit=(child:ts.Node)=>{if(ts.isCallExpression(child)&&ts.isIdentifier(child.expression)&&child.expression.text==="withRepositoryCacheStoreV1"&&child.arguments[1]&&ts.isStringLiteral(child.arguments[1]))names.push(child.arguments[1].text);ts.forEachChild(child,visit);};visit(node);return names;};
 const storageFile=parse("../🟦️.ts"),setup=declaration(storageFile,"withBazelSetupStorageV1"),full=declaration(storageFile,"withBazelStorageV1");
 expect(opened(setup)).toEqual(fixture.setup.opens);expect(opened(full)).toEqual(fixture.setup.full);
 for(const node of [setup,full])expect(opened(node)).toEqual([...node.getText().matchAll(/withRepositoryCacheStoreV1\(root,"(\w+)"/g)].map(match=>match[1]));
 const entry=parse("../../../../⌨️command/⚙️runtime/🟦️.ts"),leases=declaration(entry,"runOwnedBuildInLeasesV1");
 const admission=parse("../../../../⌨️command/🏃️task/🤝️shared/🟦️.ts"),ensure=declaration(admission,"ensureTaskDependenciesV1");
 const branches=(owner:ts.Node)=>{const found:ts.IfStatement[]=[],visit=(node:ts.Node)=>{if(ts.isIfStatement(node))found.push(node);ts.forEachChild(node,visit);};visit(owner);return found;};
 const tools=branches(leases).find(node=>node.expression.getText()==='command==="tools"');
 const guard=branches(ensure).find(node=>node.expression.getText().includes("buildOperationRequiresV1"));
 if(!tools||!guard)throw Error("Actual tool dispatch and dependency admission branches required");
 const handoff=leases.getText().indexOf("await ensureTaskDependenciesV1(root,phaseControl,{capabilities,selected,resolved,original,ancestor,invocation,previous})");
 expect(handoff).toBeGreaterThanOrEqual(0);expect(handoff).toBeLessThan(leases.getText().indexOf(tools.getText()));
 const shared=entry.statements.find(node=>ts.isImportDeclaration(node)&&ts.isStringLiteral(node.moduleSpecifier)&&node.moduleSpecifier.text==="../🏃️task/🤝️shared/🟦️.ts");
 expect(shared?.getText()).toContain("ensureTaskDependenciesV1");
 expect(tools.getText()).toContain("loadBuildBackendV1");expect(tools.getText()).toContain(".setup(");expect(tools.getText()).not.toContain("withBazelStorageV1");expect(tools.getText()).not.toContain("ensureBuildEnvironmentV1");const backendText=parse("../../🔌️backend/🟦️.ts").getText(),backend=backendText.slice(backendText.indexOf("setup("),Math.min(...["async reset(","async prepareStorage(","async cacheProbe("].map(name=>backendText.indexOf(name)).filter(at=>at>backendText.indexOf("setup("))));expect(backend.length).toBeGreaterThan(0);expect(backend).toContain("withBazelSetupStorageV1");expect(backend).not.toContain("withBazelStorageV1");expect(backend).not.toContain("ensureBuildEnvironmentV1");
 const required=new Map(catalogue.operations.map(row=>[row.name,row.requires]));
 for(const name of fixture.setup.installSkipped)expect(required.get(name),name).toBe("none");
 expect(guard.expression.getText()).toBe('buildOperationRequiresV1(command)==="dependencies"');expect(guard.thenStatement.getText()).toContain("ensureBuildEnvironmentV1");
});

test("the Bazel collector acquires storage before taking its exclusive session lease", async () => {
 const cases=JSON.parse(readFileSync(new URL("file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/💾️storage/🧪️tests/🧫️fixtures/collector-order.json"),"utf8"));
 const source=readFileSync(new URL("file:///Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🏗️bazel/📜️script.ts"),"utf8");
 const tree=ts.createSourceFile("bazel.ts",source,ts.ScriptTarget.Latest,true);
 const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="collectBazelCacheV1");
 if(!fn||!ts.isFunctionDeclaration(fn)||!fn.body)throw Error("Bazel cache collection owner required");
 const js=ts.transpileModule(fn.getText(tree).replace(/^export /,""),{compilerOptions:{target:ts.ScriptTarget.ESNext}}).outputText;
 for(const [name,expected] of Object.entries(cases)){
  const events:string[]=[];
  const scope={machinePathV1:()=>"",bazelLimits:{cacheCollectionThrottleMilliseconds:0},withBazelStorageV1:async(_r:unknown,_i:unknown,_c:unknown,run:Function)=>{events.push("image");try{return await run({paths:{}},{})}finally{events.push("release-image")}},acquireResourceLease:async()=>{events.push("collector");return name==="busy"?undefined:{release(){events.push("release-collector")}}},bazelSessionMessageV1:(key:string)=>key,bazelSlotPortV1:()=>({}),bazelHostServersV1:()=>[],bazelWorkspaceReclaimV1:()=>({}),collectBazelSessionsV1:async()=>{events.push("scan");return {packages:[],outputBases:[],temporaries:[]}}};
  const collect=new Function(...Object.keys(scope),"let lastCacheCollectionV1;"+js+";return collectBazelCacheV1;")(...Object.values(scope));
  await collect("",{},{},{dryRun:true,language:"en",signal:new AbortController().signal});
  expect<unknown>(events).toEqual(expected);
 }
});
