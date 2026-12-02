import {existsSync,readFileSync} from "node:fs";
import {dirname,join,posix} from "node:path";
import policy from "../🔣️.json" with {type:"json"};
import {rustTokensV1} from "../🧾️rust-source/🟦️.ts";

/** 🐞️ The rule a probe broke: a temporary diagnostic marker, a print or `dbg!` macro in library code, a leftover `debugger` statement. */
export type DebugProbeRuleV1="marker"|"macro"|"statement";
/** 📍️ One probe: the file, the 1-based line, the rule and the text that matched (a marker, the macro name or the statement). */
export type DebugProbeHitV1=Readonly<{file:string;line:number;rule:DebugProbeRuleV1;item:string}>;
/** 🔌️ The seams of the scan: `root` is where crate manifests are read from (without it every file counts as library code), `binary` replaces the manifest lookup, `cache` shares the lookups of one pass. */
export type DebugProbePortsV1=Readonly<{root?:string;binary?:(path:string,text:string)=>boolean;cache?:Map<string,boolean>}>;
/** 📐️ The closed policy of the probe scan. @see ../🔣️.json */
export type DebugProbePolicyV1=Readonly<typeof policy.probes>;

const rules=policy.probes;
const escape=(text:string):string=>text.replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
const markerPattern=(markers:readonly string[]):RegExp=>new RegExp(markers.map(marker=>(/^[A-Za-z0-9_]/u.test(marker)?"(?<![A-Za-z0-9_])":"")+escape(marker)).join("|"),"gu");
const statementPattern=(statements:readonly string[]):RegExp=>new RegExp("^\\s*("+statements.map(escape).join("|")+")\\s*;?\\s*(?://.*)?$","u");

const OPENING="([{",CLOSING=")]}";
/** 🧪️ The token spans of test-only items: the item or statement that follows a `#[cfg(test)]` or `#[test]` attribute, up to its closing brace or its semicolon at depth zero. */
function testSpans(tokens:ReturnType<typeof rustTokensV1>,attributes:readonly string[]):readonly (readonly [number,number])[]{
 const spans:(readonly [number,number])[]=[];
 for(let at=0;at<tokens.length;at++){
  if(tokens[at]!.text!=="#"||tokens[at+1]?.text!=="[")continue;
  let end=at+1,depth=0;
  for(;end<tokens.length;end++){const text=tokens[end]!.text;if(tokens[end]!.kind==="p"&&OPENING.includes(text))depth++;else if(tokens[end]!.kind==="p"&&CLOSING.includes(text)&&--depth===0)break;}
  if(!attributes.includes(tokens.slice(at+2,end).map(token=>token.text).join("")))continue;
  depth=0;let stop=end+1;
  for(;stop<tokens.length;stop++){
   const token=tokens[stop]!;
   if(token.kind!=="p")continue;
   if(token.text==="{"&&depth===0){let inner=0;for(;stop<tokens.length;stop++){const t=tokens[stop]!;if(t.kind==="p"&&OPENING.includes(t.text))inner++;else if(t.kind==="p"&&CLOSING.includes(t.text)&&--inner===0)break;}break;}
   if(OPENING.includes(token.text))depth++;else if(CLOSING.includes(token.text))depth--;else if(token.text===";"&&depth===0)break;
  }
  spans.push([end+1,Math.min(stop,tokens.length-1)]);
 }
 return spans;
}

/** 🧭️ Whether a Rust file is a binary target or its tool crate, where printing is the product: a file of a `bin`, `examples` or `benches` folder, a build script, a leaf test file (support folders excepted), a file with `fn main`, a file of an audited allow path, or a file of a crate whose manifest declares `[[bin]]` or `role = "tool"`. A library file never is. */
export function debugProbeBinaryV1(path:string,text:string,ports:DebugProbePortsV1={},limits:DebugProbePolicyV1=rules):boolean{
 const segments=path.split("/"),name=segments[segments.length-1]!;
 if(limits.allowPaths.some(prefix=>path.startsWith(prefix)))return true;
 if(name===limits.buildFile||segments.some(segment=>limits.binarySegments.includes(segment)))return true;
 if(segments.includes(limits.testSegment)&&!segments.some(segment=>limits.supportSegments.includes(segment)))return true;
 if(new RegExp(limits.entry,"u").test(text))return true;
 if(ports.root===undefined)return false;
 const patterns=limits.binaryManifest.map(source=>new RegExp(source,"mu"));
 for(let directory=posix.dirname(path);directory!==""&&directory!==".";directory=posix.dirname(directory)){
  const known=ports.cache?.get(directory);
  if(known!==undefined)return known;
  const manifest=join(ports.root,directory,...limits.manifest);
  if(existsSync(manifest)){
   let found=false;
   try{const source=readFileSync(manifest,"utf8");found=patterns.some(pattern=>pattern.test(source));}catch{}
   ports.cache?.set(directory,found);
   return found;
  }
 }
 return false;
}

/** 🔍️ Every probe of one source file, in line order: markers in any line of a Rust or script file; in Rust code, comments and string contents excluded, `dbg!` always and the print macros outside binary targets, test-only items, audited paths and the typed diagnostics gate; in script files the `debugger` statement. Other files, ticket folders, generated folders and the guard's own files have none. */
export function debugProbesOfV1(path:string,text:string,ports:DebugProbePortsV1={},limits:DebugProbePolicyV1=rules):readonly DebugProbeHitV1[]{
 const rust=limits.rustExtensions.some(extension=>path.endsWith(extension)),script=limits.scriptExtensions.some(extension=>path.endsWith(extension));
 if(!rust&&!script)return [];
 if(path.split("/").some(segment=>limits.exemptSegments.includes(segment))||limits.exemptPrefixes.some(prefix=>path.startsWith(prefix)))return [];
 const hits:DebugProbeHitV1[]=[],marker=markerPattern(limits.markers),statement=statementPattern(limits.statements);
 text.split("\n").forEach((line,index)=>{
  for(const match of line.matchAll(marker))hits.push({file:path,line:index+1,rule:"marker",item:match[0]});
  const found=script?statement.exec(line):null;
  if(found!==null)hits.push({file:path,line:index+1,rule:"statement",item:found[1]!});
 });
 if(rust){
  const tokens=rustTokensV1(text),lines=text.split("\n"),tests=testSpans(tokens,limits.testAttributes);let binary:boolean|undefined;
  tokens.forEach((token,at)=>{
   const next=tokens[at+1],open=tokens[at+2];
   if(token.kind!=="id"||next?.kind!=="p"||next.text!=="!"||open?.kind!=="p"||!"([{".includes(open.text))return;
   const always=(limits.alwaysMacros as readonly string[]).includes(token.text);
   if(!always&&!(limits.macros as readonly string[]).includes(token.text))return;
   if(!always){
    if(tests.some(([from,to])=>at>=from&&at<=to)||lines.slice(Math.max(0,token.line-1-limits.gateLines),token.line).some(line=>limits.gates.some(gate=>line.includes(gate))))return;
    binary??=(ports.binary??((file:string,source:string)=>debugProbeBinaryV1(file,source,ports,limits)))(path,text);if(binary)return;
   }
   hits.push({file:path,line:token.line,rule:"macro",item:token.text});
  });
 }
 return hits.sort((a,b)=>a.line-b.line||(a.rule<b.rule?-1:a.rule>b.rule?1:0));
}

/** 📚️ The allowed alternative a message names for a file: the trace and diagnostic crates for Rust, the typed notice port for scripts. */
export const debugProbeAlternativeV1=(path:string,limits:DebugProbePolicyV1=rules):string=>path.endsWith(".rs")?limits.alternative.rust:limits.alternative.script;
