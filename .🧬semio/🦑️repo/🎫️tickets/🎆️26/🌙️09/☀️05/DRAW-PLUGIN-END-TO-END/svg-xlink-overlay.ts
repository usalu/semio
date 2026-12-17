import {plugin} from "bun";
import {relative} from "node:path";
const patch=await Bun.file(new URL("./svg-xlink-writer.guarded.patch",import.meta.url)).text();
const sections=patch.split(/(?=^--- a\/)/m).filter(s=>s.startsWith("--- a/"));
const files=new Map(sections.map(s=>[s.slice(6,s.indexOf("\n")),s]));
let hits=0;
plugin({name:"xlink-overlay",setup(build){build.onLoad({filter:/\.ts$/},async args=>{
 const text=await Bun.file(args.path).text(), section=files.get(relative(process.cwd(),args.path));
 if(!section)return {contents:text,loader:"ts"};
 const old=text.match(/.*(?:\n|$)/g).filter(Boolean), output=[];let cursor=0;
 const lines=section.match(/.*(?:\n|$)/g).filter(Boolean);let i=2;
 while(i<lines.length){
  const m=/^@@ -(\d+)(?:,\d+)? \+(\d+)/.exec(lines[i++]);if(!m)throw Error("bad hunk");
  const at=Number(m[1])-1;output.push(...old.slice(cursor,at));cursor=at;
  while(i<lines.length&&!lines[i].startsWith("@@ ")){
   const line=lines[i++],sign=line[0],body=line.slice(1);
   if(sign===" "||sign==="-"){if(old[cursor]!==body)throw Error("stale "+args.path+":"+cursor);cursor++;}
   if(sign===" "||sign==="+")output.push(body);
  }
 }
 output.push(...old.slice(cursor));hits++;console.log("[xlink overlay]",args.path);
 return {contents:output.join(""),loader:"ts"};
});}});
