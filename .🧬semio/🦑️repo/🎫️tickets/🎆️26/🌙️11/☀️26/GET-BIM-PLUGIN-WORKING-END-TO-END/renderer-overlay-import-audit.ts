/** 🔎 Checks the two renderer targets against the selected staged/live source graph. */
import ts from "typescript";
import { readFileSync, readdirSync, existsSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { createHash } from "node:crypto";
import { fileURLToPath } from "node:url";

const root=process.cwd(),ticket=dirname(fileURLToPath(import.meta.url)),mode=process.argv[2]??"ab",stage=resolve(ticket,"🗑️generated",mode.startsWith("aa-")?"aa":mode.startsWith("ab-")?"ab":mode.startsWith("ac-")?"ac":mode),overrides=new Map<string,string>(),inline=new Map<string,string>();
for(const name of readdirSync(stage)){
 const dir=join(stage,name),file=join(dir,"stage.json");if(!existsSync(file))continue;
 const descriptor=JSON.parse(readFileSync(file,"utf8"));
 for(const [path,digest] of Object.entries(descriptor.objects) as [string,string][]){const target=resolve(root,path),object=join(dir,"objects",digest);if(overrides.has(target))throw Error("Duplicate staged path "+path);overrides.set(target,object);}
}
if(mode==="aa-rebased"||mode==="aa-latest")for(const [path,object] of overrides){
 const program=path.endsWith("🚀️program-dispatch/🟦️.ts"),input=path.endsWith("✍️input-views/🟦️.tsx");if(!program&&!input)continue;let source=readFileSync(object,"utf8");
 const edits=program?[[`import { browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";`,`import { commandHostIngressAvailableV1 } from "../../../📨️program-invocation/required-host-ingress.ts";\nimport { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";`],[`        const currentOwner = isCurrentEffectOwner(actionOwner);`,`        if (!commandHostIngressAvailableV1(browserInvocationDefinitionV1(invocation, targetSession), null)) {\n          return refuse("not-applied", "command host ingress is unavailable");\n        }\n        const currentOwner = isCurrentEffectOwner(actionOwner);`]]:[[ `component.kind === "number" ? uiNumberLocaleText`, `component.kind === "number" && i18n.language ? uiNumberLocaleText`],[`role={provider ? "combobox" : undefined}`,`role={component.kind === "number" ? "spinbutton" : provider ? "combobox" : undefined}`],[`{ role: "spinbutton", "aria-valuenow": value.trim()`,`{ "aria-valuenow": value.trim()`]];
 if(program&&mode==="aa-latest")edits[1]=[`  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");`,`  if (action.commandAddress) {\n    const command = browserInvocationDefinitionV1({ address: action.commandAddress, arguments: {} }, targetSession);\n    if (!commandHostIngressAvailableV1(command, null)) return refuse("not-applied", "command.host-ingress-unavailable");\n  }\n  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");`];
 for(const [before,after] of edits){if(source.split(before!).length!==2)throw Error("Rebase anchor not unique");source=source.replace(before!,after!);}inline.set(path,source);
}
const read=(path:string)=>{const key=resolve(path),object=overrides.get(key);return inline.get(key)??ts.sys.readFile(object??path);};
const host:ts.ModuleResolutionHost={fileExists:path=>overrides.has(resolve(path))||ts.sys.fileExists(path),readFile:read,directoryExists:ts.sys.directoryExists,getCurrentDirectory:()=>root,realpath:ts.sys.realpath};
const options:ts.CompilerOptions={moduleResolution:ts.ModuleResolutionKind.Bundler,module:ts.ModuleKind.ESNext,jsx:ts.JsxEmit.ReactJSX,allowImportingTsExtensions:true,resolveJsonModule:true};
const paths=["🚀️program-dispatch/🟦️.ts","✍️input-views/🟦️.tsx"];
const entries=[...overrides.keys()].filter(path=>paths.some(suffix=>path.endsWith(suffix)));
if(mode.startsWith("ab")||mode.startsWith("ac")){
 const elements=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"),program=join(elements,"🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🚀️program-dispatch/🟦️.ts"),loader=join(elements,"🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts");
 if(entries.some(path=>path===program)||overrides.has(loader))throw Error("Expected deferred program and loader");
 entries.push(program,loader);
 if(mode.startsWith("ac")){
  const plan=JSON.parse(readFileSync(join(ticket,"bim-deferred-renderer.json"),"utf8"));
  const hash=(s:string)=>createHash("sha256").update(s).digest("hex");
  for(const item of plan.dependencies){const path=resolve(root,item.path),source=read(path);if(source===undefined||hash(source)!==item.sha256||item.staged!==overrides.has(path))throw Error("Dependency pin mismatch "+item.path);console.log(`dependency ${item.path} sha256=${item.sha256}`);}
  const transfer=resolve(root,plan.reviews[2].path);if(overrides.has(transfer))throw Error("Expected deferred transfer");entries.push(transfer);
  if(mode==="ac-deferred")for(const item of plan.reviews){
   const path=resolve(root,item.path),report=readFileSync(join(ticket,item.report),"utf8"),live=read(path);if(hash(report)!==item.reportHash||live===undefined||hash(live)!==item.before)throw Error("Review or live pin mismatch "+item.path);
   const match=/^```diff\n([\s\S]*?)^```$/m.exec(report);if(!match)throw Error("Missing reviewed diff");const [from,to,...lines]=match[1]!.match(/[^\n]*\n/g)??[];
   if(from!==`--- current-live/${item.path}\n`||to!==`+++ proposed/${item.path}\n`)throw Error("Wrong diff path");let source=live;
   for(let cursor=0;cursor<lines.length;){if(!lines[cursor++]!.startsWith("@@ "))throw Error("Invalid hunk");let prior="",next="";while(cursor<lines.length&&!lines[cursor]!.startsWith("@@ ")){const row=lines[cursor++]!,marker=row[0];if(![" ","+","-"].includes(marker!))throw Error("Invalid diff line");if(marker!=="+")prior+=row.slice(1);if(marker!=="-")next+=row.slice(1);}const at=source.indexOf(prior);if(!prior||at<0||at!==source.lastIndexOf(prior))throw Error("Ambiguous hunk "+item.path);source=source.slice(0,at)+next+source.slice(at+prior.length);}
   if(hash(source)!==item.after)throw Error("Proposed pin mismatch "+item.path);inline.set(path,source);
  }
 }
 if(mode==="ab-deferred"){
  const aa=join(ticket,"🗑️generated/aa/06"),descriptor=JSON.parse(readFileSync(join(aa,"stage.json"),"utf8"));
  let dispatch=readFileSync(join(aa,"objects",descriptor.objects[relative(root,program).replaceAll("\\","/")]),"utf8");
  const edits=[[`import { browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";`,`import { commandHostIngressAvailableV1 } from "../../../📨️program-invocation/required-host-ingress.ts";\nimport { browserInvocationDefinitionV1, browserMediaInvocationV1 } from "../../../📨️program-invocation/download-negotiation.ts";`],[`  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");`,`  if (action.commandAddress) {\n    const command = browserInvocationDefinitionV1({ address: action.commandAddress, arguments: {} }, targetSession);\n    if (!commandHostIngressAvailableV1(command, null)) return refuse("not-applied", "command.host-ingress-unavailable");\n  }\n  const releaseActionWork = sessionWorkRef.current.begin(targetSession.pluginId, targetSession.instanceId, "typed-operation");`]];
  for(const [before,after] of edits){if(dispatch.split(before!).length!==2)throw Error("Dispatch anchor not unique");dispatch=dispatch.replace(before!,after!);}inline.set(program,dispatch);
  let load=readFileSync(loader,"utf8");for(const call of [`settledFaultNoticeV1(told, baseSession.app, uiTerminologyRef.current)`,`\n      const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)`,`\n              const notice = settledFaultNoticeV1(refusal, baseSession.app, uiTerminologyRef.current)`]){if(load.split(call).length!==2)throw Error("Loader anchor not unique");load=load.replace(call,call.slice(0,-1)+`, "file")`);}inline.set(loader,load);
 }
}
if(entries.length!==(mode.startsWith("ac")?4:mode.startsWith("ab")?3:2))throw Error("Unexpected renderer targets");
const diagnostics:string[]=[],modules=new Map<string,ts.SourceFile>();
function parse(path:string){path=resolve(path);const previous=modules.get(path);if(previous)return previous;const text=read(path);if(text===undefined)throw Error("Missing "+path);const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,path.endsWith(".tsx")?ts.ScriptKind.TSX:ts.ScriptKind.TS);modules.set(path,source);for(const d of (source as ts.SourceFile & {parseDiagnostics:readonly ts.Diagnostic[]}).parseDiagnostics)diagnostics.push(`${relative(root,path)}:${d.start}: ${ts.flattenDiagnosticMessageText(d.messageText," ")}`);return source;}
function resolveImport(from:string,specifier:string){return ts.resolveModuleName(specifier,from,options,host).resolvedModule?.resolvedFileName;}
function exported(path:string,name:string,seen=new Set<string>()):boolean{
 const key=resolve(path)+"#"+name;if(seen.has(key))return false;seen.add(key);const source=parse(path);
 for(const node of source.statements){
  if(ts.isExportAssignment(node)&&name==="default")return true;
  if(ts.isExportDeclaration(node)){
   const next=node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)?resolveImport(path,node.moduleSpecifier.text):undefined;
   if(node.exportClause&&ts.isNamedExports(node.exportClause))for(const item of node.exportClause.elements)if(item.name.text===name){if(!next||node.moduleSpecifier&&ts.isStringLiteral(node.moduleSpecifier)&&!node.moduleSpecifier.text.startsWith("."))return true;if(exported(next,(item.propertyName??item.name).text,seen))return true;}
   if(!node.exportClause&&next&&exported(next,name,seen))return true;
  }
  if(ts.canHaveModifiers(node)&&ts.getModifiers(node)?.some(m=>m.kind===ts.SyntaxKind.ExportKeyword)){
   if(name==="default"&&ts.getModifiers(node)?.some(m=>m.kind===ts.SyntaxKind.DefaultKeyword))return true;
   if("name" in node&&node.name&&ts.isIdentifier(node.name as ts.Node)&&(node.name as ts.Identifier).text===name)return true;
   if(ts.isVariableStatement(node)&&node.declarationList.declarations.some(decl=>ts.isIdentifier(decl.name)&&decl.name.text===name))return true;
  }
 }
 return false;
}
for(const path of entries){const source=parse(path);console.log(`target ${relative(root,path)} sha256=${createHash("sha256").update(read(path)!).digest("hex")}`);
 for(const node of source.statements){if(!ts.isImportDeclaration(node)||!ts.isStringLiteral(node.moduleSpecifier)||!node.moduleSpecifier.text.startsWith("."))continue;const spec=node.moduleSpecifier.text,resolved=resolveImport(path,spec);if(!resolved){diagnostics.push(`${relative(root,path)}: unresolved ${spec}`);continue;}if(resolved.endsWith(".json"))continue;const clause=node.importClause;if(!clause)continue;const names=[...(clause.name?["default"]:[]),...(clause.namedBindings&&ts.isNamedImports(clause.namedBindings)?clause.namedBindings.elements.map(item=>(item.propertyName??item.name).text):[])];for(const name of names)if(!exported(resolved,name))diagnostics.push(`${relative(root,path)}: ${spec} does not export ${name}`);
 }
}
const program=entries.find(path=>path.endsWith("🚀️program-dispatch/🟦️.ts"))!;
for(const [specifier,name] of [["../../../📨️program-invocation/required-host-ingress.ts","commandHostIngressAvailableV1"],["../../../📨️program-invocation/download-negotiation.ts","browserInvocationDefinitionV1"]]){
 const path=resolveImport(program,specifier!);if(!path){diagnostics.push(`missing ${specifier}`);continue;}
 const declaration=parse(path).statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text===name);
 if(!declaration||!ts.isFunctionDeclaration(declaration)||declaration.parameters.length!==2)diagnostics.push(`unexpected declaration ${name}`);
 else console.log(`declaration ${name} has two parameters in ${relative(root,path)}`);
}
const input=parse(entries.find(path=>path.endsWith("✍️input-views/🟦️.tsx"))!);
function jsx(node:ts.Node){if(ts.isJsxSelfClosingElement(node)||ts.isJsxOpeningElement(node)){const names=node.attributes.properties.filter(ts.isJsxAttribute).map(attribute=>attribute.name.getText(input));if(names.length!==new Set(names).size)diagnostics.push(`duplicate JSX attribute at ${node.pos}`);}ts.forEachChild(node,jsx);}jsx(input);
if(mode.startsWith("ab")||mode.startsWith("ac")){
 const loader=entries.find(path=>path.endsWith("📥️document-load-effects/🟦️.ts"))!,helper=resolveImport(loader,"../../../🛠️ShellHelpers/🛣️route-and-chrome/🟦️.tsx");
 const decl=helper&&parse(helper).statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="settledFaultNoticeV1");
 if(!decl||!ts.isFunctionDeclaration(decl)||decl.parameters.length!==4||!decl.parameters[3]?.questionToken)diagnostics.push("missing optional file-subject declaration");
 else console.log("staged settledFaultNoticeV1 has optional fourth parameter");
}
if(mode.startsWith("ac")){
 const elements=resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements");
 for(const [suffix,name,count] of [["🛠️ShellHelpers/🔩️plumbing/🟦️.ts","shellHistoryProjectionAfterPatchV1",3],["🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts","supersededForNewDocumentV1",4]] as const){
  const node=parse(join(elements,suffix)).statements.find(item=>ts.isFunctionDeclaration(item)&&item.name?.text===name);
  if(!node||!ts.isFunctionDeclaration(node)||node.parameters.length!==count||name==="supersededForNewDocumentV1"&&(!node.parameters[3]?.questionToken||node.parameters[3]?.type?.getText()!=="AbortSignal"))diagnostics.push(`unexpected declaration ${name}`);else console.log(`declaration ${name} has ${count} parameters`);
 }
 const contract=parse(join(elements,"🔌️PluginRuntime/🧷️handle-contract/🟦️.ts"));let history=false;
 function check(node:ts.Node){if(ts.isPropertySignature(node)&&node.name?.getText(contract)==="readHistory"&&node.type&&ts.isFunctionTypeNode(node.type)&&node.type.parameters.length===1&&node.type.parameters[0]?.type?.getText(contract)==="number"&&node.type.type.getText(contract)==="Promise<HistoryPatch>")history=true;ts.forEachChild(node,check);}check(contract);
 if(!history)diagnostics.push("unexpected readHistory contract");else console.log("declaration readHistory(instanceId: number): Promise<HistoryPatch>");
}
console.log(`checked ${entries.length} targets and ${modules.size} parsed modules`);for(const problem of diagnostics)console.error(problem);if(diagnostics.length)process.exitCode=1;
