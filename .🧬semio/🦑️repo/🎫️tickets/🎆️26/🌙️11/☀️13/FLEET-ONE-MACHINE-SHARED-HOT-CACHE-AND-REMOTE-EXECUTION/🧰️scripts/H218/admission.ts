/** H218: taxonomy admission of every NEW folder and file name of staged trees. usage: bun admission.ts <stage-dir>... ; judged with the repo's own canonicalTaxonomyEmoji, semanticDirectoryKindId and fileKindIdForSourcePath; a control row per name that is already live shows what the repo answers for admitted names. */
import {existsSync,readdirSync,statSync} from "node:fs";
import {join,relative} from "node:path";
const root="/Users/ueli/Documents/semio",lib=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery");
const {canonicalTaxonomyEmoji}=await import(join(lib,"📜️taxonomy-contracts/🟦️.ts"));
const {semanticDirectoryKindId,fileKindIdForSourcePath,loadTaxonomy}=await import(join(lib,"📜️taxonomy-contracts/🟦️.ts")).then(async m=>({...m,...(await import(join(lib,"🔐️taxonomy-authority/🟦️.ts")))}));
const taxonomy=loadTaxonomy(),segmenter=new Intl.Segmenter("en",{granularity:"grapheme"});
const walk=(dir:string):string[]=>readdirSync(dir).flatMap(name=>{const path=join(dir,name);return statSync(path).isDirectory()?walk(path):[path];});
const rows:string[]=[];let bad=0;const seen=new Set<string>();
for(const stage of process.argv.slice(2))for(const file of walk(join(stage,"tree"))){
 const rel=relative(join(stage,"tree"),file).split("/");
 for(let i=0;i<rel.length;i++){
  const prefix=rel.slice(0,i+1).join("/"),name=rel[i]!,isFile=i===rel.length-1;if(existsSync(join(root,prefix))||seen.has(prefix))continue;seen.add(prefix);
  const first=[...segmenter.segment(name)][0]!.segment,slug=name.slice(first.length);
  const emojiOk=/^\p{Extended_Pictographic}/u.test(name)?canonicalTaxonomyEmoji(first):/^[A-Za-z0-9.]/.test(name);
  const kind=isFile?fileKindIdForSourcePath(name,taxonomy):(()=>{try{return semanticDirectoryKindId(name,taxonomy,{});}catch(error){return "ERR "+(error as Error).message;}})();
  const slugOk=isFile?true:/^[a-z0-9]+(-[a-z0-9]+)*$/.test(slug);
  const ok=emojiOk&&slugOk;if(!ok)bad++;rows.push(`${ok?"ok ":"BAD"} ${isFile?"file":"dir "} ${JSON.stringify(name)} emoji=${emojiOk} slug=${slugOk} kind=${kind}`);
 }
}
console.log(rows.join("\n"));console.log("bad",bad);
const control=["💊️remedies","🔁️graph-laws","🧪️tests","🧬️schema","📖️texts","🧫️fixtures","🚧️limits","🧮️matrix"];
console.log("control (live names):",control.map(name=>name+"="+(()=>{try{return semanticDirectoryKindId(name,taxonomy,{});}catch(error){return "ERR";}})()).join(" "));
console.log("control files:",["🟦️.ts","🔣️.json","🐍️.py","🟨️.mjs","🔣️allowlist.json","🔣️.json"].map(name=>name+"="+fileKindIdForSourcePath(name,taxonomy)).join(" "));
