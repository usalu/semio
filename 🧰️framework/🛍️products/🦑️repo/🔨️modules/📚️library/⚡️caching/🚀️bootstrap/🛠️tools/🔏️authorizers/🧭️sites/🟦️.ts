import {noticeLanguagesV1} from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{isBuiltin}from"node:module";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};
import { isRuntimeBuiltinSpecifierV1 } from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import { TranspilerV1 } from "../../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🔬️source/🟦️.ts";
import {optionalModuleSpecifiersV1} from "../../../../../🏗️build/🧮️task-model/🔎️module-references/🟦️.ts";
const policy=schema.$defs.Policy.const,messages=schema.$defs.Messages.const;
/** 🧭️ One literal module specifier a source file asks for; a lenient site is derived from text rather than the scanner, so a miss is not fatal. */
export interface ClosureLiteralSiteV1{readonly kind:"static"|"dynamic"|"require"|"resolve"|"create-require";readonly specifier:string;readonly lenient:boolean;readonly scanned:boolean}
/** 🧩️ The text codes a refusal can carry. */
export type ClosureRefusalCodeV1=keyof typeof messages;
const quoted=String.raw`(?<q>["'\x60])(?<lit>[^"'\x60\\\r\n$]+)\k<q>`,creatorNames=(source:string)=>["createRequire",...[...source.matchAll(/createRequire\s+as\s+([A-Za-z_$][\w$]*)/gu)].map(match=>match[1]!.replaceAll("$","\\$"))].join("|"),created=(names:string)=>new RegExp(String.raw`(?<![\w$.])(?:${names})\s*\((?:[^()]|\((?:[^()]|\([^()]*\))*\))*\)\s*(?<resolve>\.resolve(?:Admitted)?)?\s*\(\s*${quoted}\s*\)`,"gu"),bound=(names:string)=>new RegExp(String.raw`(?<![\w$.])([A-Za-z_$][\w$]*)\s*=\s*(?:[\w$]+\.)?(?:${names})\s*\(`,"gu"),meta=new RegExp(String.raw`import\.meta\.resolve\s*\(\s*${quoted}\s*\)`,"gu");
/** 🪤️ Finds `import {type A} from "x"` and `export {type A} from "x"`: the scanners treat them as erased like TypeScript, yet type stripping keeps the bare `import {} from "x"` that Node still loads, so a capture must follow them too. */
const inlineTypeOnly=/(?:^|[;{}\n])[ \t]*(?:import|export)[ \t]*\{([^}"';]*)\}[ \t]*from[ \t]*(["'])([^"'\n]+)\2/gu;
const namedCall=(name:string)=>new RegExp(String.raw`(?<![\w$.])${name.replaceAll("$","\\$")}\s*(?<resolve>\.resolve(?:Admitted)?)?\s*\(\s*${quoted}\s*\)`,"gu");
/** 🧩️ Selects the parser for each captured JavaScript or TypeScript source; the capture, the authorizer bundle step, the native bundle and the loader all ask here. */
export function closureSourceLoaderV1(path:string):"js"|"jsx"|"ts"|"tsx"{return path.endsWith(".tsx")?"tsx":path.endsWith(".jsx")?"jsx":/\.[cm]?ts$/u.test(path)?"ts":"js";}
/** 🔎️ Lists every literal import, dynamic import, require, createRequire(...)("x"), require.resolve and import.meta.resolve specifier of one source file; a file with more distinct specifiers than the family bound is refused in both languages, never truncated. */
export function closureLiteralSitesV1(path:string,source:string):readonly ClosureLiteralSiteV1[]{
 const rows=new Map<string,ClosureLiteralSiteV1>(),add=(kind:ClosureLiteralSiteV1["kind"],specifier:string,lenient:boolean,scanned=false)=>{if(!specifier)return;if(rows.size>=policy.maximumSitesPerFile&&!rows.has(specifier))throw closureRefusalV1("sites-bounded",{importer:path,detail:"maximumSitesPerFile="+policy.maximumSitesPerFile});const earlier=rows.get(specifier),eager=earlier?.kind==="dynamic"&&kind!=="dynamic"&&!lenient;if(!earlier||eager||earlier.lenient&&!lenient||!earlier.scanned&&scanned)rows.set(specifier,Object.freeze({kind:earlier&&earlier.kind!=="dynamic"&&kind==="dynamic"?earlier.kind:kind,specifier,lenient:lenient&&(earlier?.lenient??true),scanned:scanned||earlier?.scanned===true}));};
 const kinds={"import-statement":"static","dynamic-import":"dynamic","require-call":"require","require-resolve":"resolve","import-rule":"static"} as const,loader=closureSourceLoaderV1(path),scanner=new TranspilerV1({loader,...loader==="tsx"||loader==="jsx"?{jsxRuntime:"automatic-development" as const}:{},target:"node",define:{"import.meta.vitest":"undefined"}});
 try{const optional=optionalModuleSpecifiersV1(source);for(const row of /\.c(?:js|ts)$/u.test(path)?scanner.scanImports(source):scanner.scan(source).imports)add(kinds[row.kind as keyof typeof kinds]??"static",row.path,row.kind==="dynamic-import"&&optional.has(row.path),true);}catch(error){if(error&&typeof error==="object"&&"message"in error&&typeof error.message==="string"){const coordinate=path.slice(0,256),message=error.message;Object.defineProperties(error,{sourcePath:{value:coordinate,enumerable:true,configurable:true},sourceLoader:{value:loader,enumerable:true,configurable:true}});error.message=message+" [source="+JSON.stringify(coordinate)+"; loader="+loader+"]";}throw error;}
 if(loader==="ts"||loader==="tsx")for(const match of source.matchAll(inlineTypeOnly))if(match[1]!.split(",").map(part=>part.trim()).filter(Boolean).every(part=>/^type\s/u.test(part)))add("static",match[3]!,true,true);
 if(source.includes("createRequire")){const creators=creatorNames(source);for(const match of source.matchAll(created(creators)))add(match.groups!.resolve?"resolve":"create-require",match.groups!.lit!,!/^[./]/u.test(match.groups!.lit!));const names=new Set(["require"]);for(const match of source.matchAll(bound(creators)))names.add(match[1]!);for(const name of names)for(const match of source.matchAll(namedCall(name)))add(match.groups!.resolve?"resolve":"require",match.groups!.lit!,true);}
 else if(source.includes("require"))for(const match of source.matchAll(namedCall("require")))add(match.groups!.resolve?"resolve":"require",match.groups!.lit!,true);
 if(source.includes("import.meta.resolve"))for(const match of source.matchAll(meta))add("resolve",match.groups!.lit!,true);
 return Object.freeze([...rows.values()]);
}
/** 🏷️ Names how a specifier is addressed: a runtime builtin, a relative or absolute path, another URL scheme, or a package. */
export function closureSpecifierKindV1(specifier:string):"builtin"|"relative"|"absolute"|"scheme"|"package"{return specifier.startsWith("node:")||isRuntimeBuiltinSpecifierV1(specifier)||isBuiltin(specifier)?"builtin":specifier.startsWith(".")?"relative":specifier.startsWith("/")||/^[A-Za-z]:[\\/]/u.test(specifier)?"absolute":/^[a-z][a-z0-9+.-]*:/iu.test(specifier)?"scheme":"package";}
/** 📦️ Reads the package name of a bare specifier, including its scope. */
export function closurePackageNameV1(specifier:string):string{const parts=specifier.split("/");return specifier.startsWith("@")?parts.slice(0,2).join("/"):parts[0]!;}
/** 🗣️ Renders one refusal in the language the door exported as `SEMIO_LANGUAGE`, or in every language when none is exported; self-contained (no import) so loaders can embed its source. */
export function closureRefusalTextV1(table:Readonly<Record<string,Readonly<Record<string,Readonly<{refusal:string;fix:string}>>>>>,code:string,fields:Readonly<Record<string,string|null|undefined>>,environment:Readonly<Record<string,string|undefined>>):string{
 const row=table[code];if(!row)return code+": "+JSON.stringify(fields);const tag=environment.SEMIO_LANGUAGE,languages=tag&&row[tag]?[tag]:Object.keys(row),fill=(text:string)=>text.replace(/\{(\w+)\}/gu,(_all,key:string)=>String(fields[key]??"?"));
 return languages.map(language=>fill(row[language]!.refusal)+". "+fill(row[language]!.fix)).join(" | ");
}
/** 🧾️ Binds the refusal texts of this repository to the process environment. */
export function closureRefusalV1(code:ClosureRefusalCodeV1,fields:Readonly<Record<string,string|null|undefined>>,environment:Readonly<Record<string,string|undefined>>=process.env):Error{const languages=noticeLanguagesV1(Object.keys(messages[code]),environment);return Error(closureRefusalTextV1(messages,code,fields,{SEMIO_LANGUAGE:languages.length===1?languages.at(0):undefined}));}
/** 🧬️ The refusal text table the loaders embed. */
export const closureRefusalMessagesV1=messages;
/** 📍️ Where the refusal catalog sits, relative to the repository root: a snapshot that carries this file renders every refusal after its authentication from it, so a loader never inlines the catalog and its command line stays bounded however the catalog grows; only the refusals raised while the snapshot itself is read, before anything is authenticated, are machine tokens. */
export const closureRefusalCatalogPathV1=policy.catalogPath;
/** 🗃️ Reads the refusal table out of the base64 bytes of the catalog file as a snapshot row carries them, once their declared hash holds; undefined for anything else, so the refusal then names its code and fields; self-contained so loaders can embed its source. */
export function closureRefusalCatalogTableV1(encoded:string|undefined,sha256:string|undefined,hash:(bytes:Uint8Array)=>string):Readonly<Record<string,Readonly<Record<string,Readonly<{refusal:string;fix:string}>>>>>|undefined{
 try{const bytes=Buffer.from(encoded??"","base64");if(!encoded||bytes.toString("base64")!==encoded||hash(bytes)!==sha256)return undefined;const table=JSON.parse(bytes.toString("utf8"))?.$defs?.Messages?.const;return table&&typeof table==="object"?table:undefined;}catch{return undefined;}
}
/** 🔖️ The target schemes of derived import-map entries. */
export const closureTargetSchemesV1=Object.freeze({installed:policy.installedScheme,root:policy.rootScheme});
/** 🕳️ The version a target records for a package no installation held when its importer was captured. */
export const closureAbsentVersionV1=policy.absentVersion;
/** 🚪️ One place where a module names another module of the repository as a process or thread entry without importing it: `new URL("./x.mjs", import.meta.url)` (the form of `new Worker(...)`, `fork(...)` and `spawn(process.execPath, [fileURLToPath(...)])`) or `join|resolve(import.meta.dir|dirname, "a", "b.ts")`. A literal site carries the module path relative to the declaring file's directory; a computed one has `specifier` null and `text` names the call. */
export interface ClosureEntrySiteV1{readonly form:"url"|"directory";readonly specifier:string|null;readonly text:string;readonly line:number}
const entryModule=/\.(?:[cm]?[jt]sx?)$/u,entryTest=/(?:^|\/)🧪️tests\/|\.(?:test|spec)\.[cm]?[jt]sx?$/u,entryQuote=/^(["'\x60])([^"'\x60\\\r\n$]*)\1$/u;
/** 🫥️ The source with its comments blanked to spaces (newlines kept), string, template and regular-expression-free text left as written, so a site named in a comment is no site. */
function entryMaskedV1(source:string):string{
 let out="";
 for(let at=0;at<source.length;){
  const c=source[at]!,next=source[at+1];
  if(c==="/"&&next==="/"){const end=source.indexOf("\n",at);const stop=end<0?source.length:end;out+=" ".repeat(stop-at);at=stop;continue;}
  if(c==="/"&&next==="*"){const end=source.indexOf("*/",at+2);const stop=end<0?source.length:end+2;out+=source.slice(at,stop).replace(/[^\n]/gu," ");at=stop;continue;}
  if(c==="/"&&/(?:^|[(,=:[!&|?{};+\-*%<>~^]|\breturn|\btypeof|\bcase)\s*$/u.test(out.slice(-12))){let end=at+1,inClass=false;for(;end<source.length&&source[end]!=="\n"&&(inClass||source[end]!=="/");end++){if(source[end]==="\\")end++;else if(source[end]==="[")inClass=true;else if(source[end]==="]")inClass=false;}if(source[end]==="/"){out+=" ".repeat(end+1-at);at=end+1;continue;}}
  if(c==="\""||c==="'"||c==="\x60"){let end=at+1;for(;end<source.length&&source[end]!==c;end++){if(source[end]==="\\")end++;else if(c==="\x60"&&source[end]==="$"&&source[end+1]==="{"){let depth=1;for(end+=2;end<source.length&&depth>0;end++){if(source[end]==="{")depth++;else if(source[end]==="}")depth--;}end--;}}out+=source.slice(at,end+1);at=end+1;continue;}
  out+=c;at++;
 }
 return out;
}
/** ✂️ Splits the arguments of the call whose `(` sits at `open` at depth zero; undefined when the call never closes. */
function entryArgumentsV1(text:string,open:number):string[]|undefined{
 const args:string[]=[];let depth=0,start=open+1;
 for(let at=open;at<text.length;at++){
  const c=text[at]!;
  if(c==="\""||c==="'"||c==="\x60"){for(at++;at<text.length&&text[at]!==c;at++){if(text[at]==="\\")at++;else if(c==="\x60"&&text[at]==="$"&&text[at+1]==="{"){let inner=1;for(at+=2;at<text.length&&inner>0;at++){if(text[at]==="{")inner++;else if(text[at]==="}")inner--;}at--;}}continue;}
  if(c==="("||c==="["||c==="{")depth++;
  else if(c===")"||c==="]"||c==="}"){depth--;if(depth===0){args.push(text.slice(start,at).trim());return args;}}
  else if(c===","&&depth===1){args.push(text.slice(start,at).trim());start=at+1;}
 }
 return undefined;
}
/** 🚪️ Lists the entry sites of one source file: every `new URL(x, import.meta.url)` (or a base bound from it) and every `join|resolve(import.meta.dir|import.meta.dirname, ...)` whose literal result names a module file outside the test trees (a test file is never a process entry of the implementation), plus every such call that is computed, so a capture follows the first kind and refuses the second unless the owner declares it.
 * @see ../🟦️.ts the walk that follows literal sites and the table that declares computed ones */
export function closureEntrySitesV1(path:string,source:string):readonly ClosureEntrySiteV1[]{
 if(!source.includes("import.meta"))return[];
 const text=entryMaskedV1(source.replace(/^#![^\r\n]*/u,"")),rows:ClosureEntrySiteV1[]=[],line=(at:number)=>text.slice(0,at).split("\n").length;
 const bound=(base:string)=>/^import\.meta\.url$/u.test(base)||/import\.meta\.semioPhysicalSourceURL/u.test(base)||/^[A-Za-z_$][\w$]*$/u.test(base)&&new RegExp("(?<![\\w$.])"+base.replaceAll("$","\\$")+"\\s*=\\s*[^;]*?import\\.meta\\.(?:url|semioPhysicalSourceURL)","u").test(text);
 const named=(name:string)=>/^[A-Za-z_$][\w$]*$/u.test(name)?new RegExp("(?<![\\w$.])"+name.replaceAll("$","\\$")+"\\s*=\\s*([\"'\x60])([^\"'\x60\\\\\\r\\n$]*)\\1","u").exec(text)?.[2]:undefined;
 const literal=(argument:string):string|null|undefined=>{const match=entryQuote.exec(argument);return match?match[2]!:argument.startsWith("\x60")||/^["']/u.test(argument)?undefined:named(argument)??null;};
 for(const found of text.matchAll(/(?<![\w$.])new\s+URL\s*\(/gu)){
  const open=found.index!+found[0].length-1,args=entryArgumentsV1(text,open);
  if(!args||args.length<2||!bound(args[1]!))continue;
  const value=literal(args[0]!);
  if(value!==null&&value!==undefined){if(/^\.{1,2}\//u.test(value)&&entryModule.test(value)&&!entryTest.test(value))rows.push(Object.freeze({form:"url",specifier:value,text:"new URL("+args[0]+", "+args[1]+")",line:line(found.index!)}));continue;}
  rows.push(Object.freeze({form:"url",specifier:null,text:"new URL("+args[0]!.replace(/\s+/gu," ").slice(0,80)+", "+args[1]+")",line:line(found.index!)}));
 }
 for(const found of text.matchAll(/(?<![\w$])(?:path\.)?(?:join|resolve)\s*\(\s*import\.meta\.(?:dir|dirname)\s*,/gu)){
  const open=found[0].indexOf("(")+found.index!,args=entryArgumentsV1(text,open);
  if(!args||args.length<2)continue;
  const parts=args.slice(1).map(literal);
  if(parts.some(part=>part===null||part===undefined)){rows.push(Object.freeze({form:"directory",specifier:null,text:found[0].replace(/\s*,$/u,"")+" "+args.slice(1).join(", ").replace(/\s+/gu," ").slice(0,80)+")",line:line(found.index!)}));continue;}
  const joined=(parts as string[]).join("/").replaceAll("\\","/");
  if(entryModule.test(joined)&&!entryTest.test(joined)&&!joined.startsWith("/"))rows.push(Object.freeze({form:"directory",specifier:joined.startsWith(".")?joined:"./"+joined,text:found[0].replace(/\s*,$/u,"")+" "+args.slice(1).join(", ")+")",line:line(found.index!)}));
 }
 return Object.freeze(rows);
}
