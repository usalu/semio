/** 🔌️ The ports of the tool check: the site scanner, entry-site law, syntax rows, sealed Node strict parse, named-export and schema rows of the builder itself, the member evaluation with the export tables of `🧩️missing-half`, and the file lists of the last good tools. The builder is loaded from the checkout that is examined, so the check runs from a stage and while the tools themselves are blocked. It reads only.
 * @see ../🟦️.ts
 * @see ../🧮️members/🟦️.ts
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts `closureLiteralSitesV1`, `closureEntrySitesV1`, `closureSpecifierKindV1`
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts `requireNxAuthorizerEntrySitesDeclaredV1`
 * @see ../../../../📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts `syntaxRowsOfSnapshotV1`, `missingExportRowsOfSnapshotV1` (the export check), `schemaRowsOfSnapshotV1`
 * @see ../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts the capture walk
 * @see ../../../../📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts the refusal rows */
import {createHash} from "node:crypto";
import {createRequire} from "node:module";
import {readdirSync,readFileSync,realpathSync,statSync} from "node:fs";
import {join,posix,relative,resolve,sep} from "node:path";
import {landLiveBytesV1,landLiveTextV1} from "../../../../📚️library/🏗️build/🚉️land/📖️live-read/🟦️.ts";
import {memberRowsV1,type MemberModuleV1} from "../🧮️members/🟦️.ts";
import {memberFactsV1} from "../🧮️members/🔌️typescript/🟦️.ts";
import {TOOL_CHECK_POLICY_V1,toolTextV1,type ToolFaultV1,type ToolPortsV1,type ToolReachV1,type ToolRefV1,type ToolViewV1} from "../🟦️.ts";

const LIBRARY="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",MISSING="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️missing-half",AUTHORIZERS=LIBRARY+"/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers";

/** 🗂️ The last good tools of a checkout: every file any entry holds, its recorded hashes, its importers and its resolved imports. */
export type ToolLastGoodV1=ToolReachV1&Readonly<{entries:number;paths():readonly string[];known(importer:string,specifier:string):string|undefined}>;

/** 📚️ Folds file lists (`path`, `sha256`, `imports`) into one lookup. */
export function toolLastGoodV1(lists:readonly (readonly Readonly<{path:string;sha256:string;imports:Readonly<Record<string,string>>}>[])[]):ToolLastGoodV1{
 const hashes=new Map<string,Set<string>>(),imports=new Map<string,Record<string,string>>(),importers=new Map<string,Set<string>>();
 for(const list of lists)for(const file of list){
  (hashes.get(file.path)??hashes.set(file.path,new Set()).get(file.path)!).add(file.sha256);
  Object.assign(imports.get(file.path)??imports.set(file.path,{}).get(file.path)!,file.imports);
  for(const target of Object.values(file.imports))(importers.get(target)??importers.set(target,new Set()).get(target)!).add(file.path);
 }
 return {entries:lists.length,unchanged:(path,bytes)=>{const held=hashes.get(path);return held!==undefined&&held.size===1&&held.has(createHash("sha256").update(bytes).digest("hex"));},has:path=>hashes.has(path),importers:path=>[...importers.get(path)??[]],paths:()=>[...hashes.keys()],known:(importer,specifier)=>imports.get(importer)?.[specifier]};
}

/** 📖️ Reads the pointer and file list of every entry of the implementation store; an entry without a good generation has none. */
export function toolReadLastGoodV1(root:string):ToolLastGoodV1{
 const store=join(root,...TOOL_CHECK_POLICY_V1.implementationStore.split("/")),lists:Parameters<typeof toolLastGoodV1>[0][number][]=[];
 for(const name of readdirSync(store)){
  try{const pointer=JSON.parse(readFileSync(join(store,name,"current.json"),"utf8")) as {digest:string};lists.push((JSON.parse(readFileSync(join(store,name,pointer.digest+".json"),"utf8")) as {files:Parameters<typeof toolLastGoodV1>[0][number]}).files);}
  catch(error){if(!["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))throw error;}
 }
 return toolLastGoodV1(lists);
}

/** 👓️ Live with the trees of stage folders on top, a later stage over an earlier one, each with its deletions. */
export function toolViewV1(root:string,stages:string|readonly string[]=[]):ToolViewV1{
 const layers=[stages].flat().map(stage=>({tree:join(stage,"tree"),deleted:new Set((JSON.parse(landLiveTextV1(join(stage,"stage.json"))) as {deletes?:string[]}).deletes??[])})).reverse();
 const bytesOf=(file:string):Uint8Array|undefined=>{try{return statSync(file).isFile()?landLiveBytesV1(file):undefined;}catch(error){if(["ENOENT","ENOTDIR"].includes((error as NodeJS.ErrnoException).code??""))return undefined;throw error;}};
 return {read:path=>{
  for(const layer of layers){if(layer.deleted.has(path))return undefined;const bytes=bytesOf(join(layer.tree,path));if(bytes!==undefined)return bytes;}
  return bytesOf(join(root,path));
 }};
}

/** 🕰️ Everything of the last good tools that the view no longer holds with the recorded bytes: what was put since, as far as the tools reach it (new files are found by the walk). */
export function toolChangedSinceV1(view:ToolViewV1,last:ToolLastGoodV1):readonly string[]{
 return last.paths().filter(path=>{const bytes=view.read(path);return bytes===undefined||!last.unchanged(path,bytes);}).sort();
}

/** 🧶️ What the capture follows from one source: the builder's literal import sites and its literal entry sites (lenient, as the capture treats them). The one place that decides it here, to be replaced by the builder's own function once it exports one. */
export function toolReferencesV1(sites:Pick<typeof import("../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts"),"closureLiteralSitesV1"|"closureEntrySitesV1">,path:string,text:string):readonly ToolRefV1[]{
 const source=text.replace(/^#![^\r\n]*/u,""),lineOf=(specifier:string):number=>{const index=source.indexOf(specifier);return index<0?0:source.slice(0,index).split("\n").length;};
 const rows:ToolRefV1[]=sites.closureLiteralSitesV1(path,source).map(row=>({specifier:row.specifier,line:lineOf(row.specifier),lenient:row.lenient,dynamic:row.kind==="dynamic"})),named=new Set(rows.map(row=>row.specifier));
 for(const site of sites.closureEntrySitesV1(path,source))if(site.specifier!==null&&!named.has(site.specifier)){named.add(site.specifier);rows.push({specifier:site.specifier,line:site.line,lenient:true,dynamic:true});}
 return rows;
}

/** 🏗️ Binds the builder's functions of the checkout `root` to the ports. */
export async function toolBuilderPortsV1(root:string,view:ToolViewV1,last:ToolLastGoodV1,language:"en"|"de",signal?:AbortSignal):Promise<ToolPortsV1>{
 const load=<T>(path:string):Promise<T>=>import(join(root,path)) as Promise<T>;
 const [sites,authorizers,promotion,strict,runtime,halves,adapters]=await Promise.all([
  load<typeof import("../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧭️sites/🟦️.ts")>(AUTHORIZERS+"/🧭️sites/🟦️.ts"),
  load<typeof import("../../../../📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts")>(AUTHORIZERS+"/🟦️.ts"),
  load<typeof import("../../../../📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts")>(LIBRARY+"/🏗️build/🏛️sealed/📤️promotion/🟦️.ts"),
  load<typeof import("../../../../📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts")>(LIBRARY+"/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts"),
  load<typeof import("../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts")>("🧰️framework/📦️packages/🟦️typescript/⚙️runtime/🚀️process/🟦️.ts"),
 load<typeof import("../../../🧩️missing-half/🟦️.ts")>(MISSING+"/🟦️.ts"),
  load<typeof import("../../../🧩️missing-half/🔌️adapters/🟦️.ts")>(MISSING+"/🔌️adapters/🟦️.ts"),
 ]);
 const parse=memberFactsV1(createRequire(join(root,"package.json"))("typescript") as typeof import("typescript"));
 const textOf=(path:string):string|undefined=>{const bytes=view.read(path);return bytes===undefined?undefined:Buffer.from(bytes).toString("utf8");};
 const moduleAt=(path:string):MemberModuleV1|undefined=>{
  const text=textOf(path);
  if(text===undefined)return undefined;
  if(path.endsWith(".json")){try{return {kind:"json",path,value:JSON.parse(text) as unknown};}catch{return undefined;}}
  if(!/(?<!\.d)\.(?:ts|tsx|mts|mjs|js)$/u.test(path))return undefined;
  return {kind:"code",path,names:/\bmodule\.exports\b|\bexports\.[\w$]+\s*=/u.test(text)?undefined:halves.exportedNamesV1(path,{text:textOf},adapters.typescriptFactsV1)};
 };
 const external=new Set([...authorizers.nxAuthorizerExternalModulesV1,...authorizers.nxAuthorizerInstalledPackagesV1]),real=realpathSync(root);
 const at=(path:string)=>view.read(path)===undefined?{kind:"absent" as const,path}:{kind:"file" as const,path};
 return {
  references:(path,text)=>toolReferencesV1(sites,path,text),
  async resolve(reference,importer){
   const {specifier}=reference,kind=sites.closureSpecifierKindV1(specifier);
   if(kind==="relative"){const path=posix.normalize(posix.join(posix.dirname(importer),specifier));return path.startsWith("../")?{kind:"outside"}:at(path);}
   if(kind!=="package"||external.has(specifier))return {kind:"outside"};
   const known=last.known(importer,specifier);
   if(known!==undefined)return /^[a-z]+:/u.test(known)?{kind:"outside"}:at(known);
   try{
    const path=relative(real,realpathSync(await runtime.runtimeResolveV1(specifier,resolve(root,posix.dirname(importer))))).split(sep).join("/");
    return path.startsWith("../")||path.split("/").includes("node_modules")?{kind:"outside"}:at(path);
   }catch{return reference.dynamic?{kind:"outside"}:{kind:"absent",path:specifier};}
  },
  site(path,bytes){
   try{authorizers.requireNxAuthorizerEntrySitesDeclaredV1(new Map([[path,bytes]]),{SEMIO_LANGUAGE:language});return undefined;}
   catch(error){return String((error as Error).message);}
  },
  syntax:files=>promotion.syntaxRowsOfSnapshotV1(files),
  async compile(files){
   const result=await strict.strictParseRowsV1(root,files,{languages:[language],...signal?{signal}:{}});
   if(result.failure)throw Error(result.failure.message);
   return result.rows;
  },
  exports:(files,checked)=>promotion.missingExportRowsOfSnapshotV1(files,undefined,checked),
  schemas:(files,checked)=>promotion.schemaRowsOfSnapshotV1(files,undefined,checked),
  stars:(path,text)=>/\bexport\s*\*\s*from\b/u.test(text)?parse(path,text).stars:[],
  members(checked,target,signal){
   const rows:(ToolFaultV1&Readonly<{name:string|null}>)[]=[],modules=new Map<string,MemberModuleV1|undefined>();
   for(const source of checked){
    signal?.throwIfAborted();
    if(!/\.(?:ts|tsx|mts|cts|mjs|js)$/u.test(source.path))continue;
    const text=source.bytes().toString("utf8");
    if(!/\b(?:import|export)\b/u.test(text))continue;
    const moduleOf=(specifier:string):MemberModuleV1|undefined=>{const path=target(source.path,specifier);if(path===undefined)return undefined;if(!modules.has(path))modules.set(path,moduleAt(path));return modules.get(path);};
    for(const row of memberRowsV1(parse(source.path,text),moduleOf))rows.push(row.kind==="missing-member"?{kind:row.kind,path:source.path,line:row.line,target:row.target,reason:toolTextV1("missingMember",language,{read:row.read,of:row.of,module:row.target}),name:null}:{kind:row.kind,path:source.path,line:row.line,target:row.target,reason:toolTextV1("missingName",language,{name:row.name,module:row.target,specifier:row.specifier}),name:row.name});
   }
   return rows;
  },
 };
}
