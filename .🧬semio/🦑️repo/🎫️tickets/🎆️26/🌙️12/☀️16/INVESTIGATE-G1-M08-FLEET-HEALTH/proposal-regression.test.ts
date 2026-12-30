import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";

const patch=readFileSync(join(import.meta.dir,"🗑️generated",process.env.SEMIO_PROMOTION_PATCH??"reconciled-promotion-from-local.patch"),"utf8").split("\n");
const changes=new Map<string,{start:number;before:string[];after:string[]}[]>();
for(let i=0;i<patch.length;){
 const head=patch[i++];
 if(!head?.startsWith("--- "))continue;
 const path=head.slice(4),next=patch[i++];
 if(next!==("+++ "+path))throw Error("patch path mismatch");
 const hunks:{start:number;before:string[];after:string[]}[]=[];
 while(i<patch.length&&!patch[i]!.startsWith("--- ")){
  const line=patch[i++]!;
  if(!line.startsWith("@@ "))continue;
  const match=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(line);
  if(!match)throw Error("invalid hunk");
  const hunk={start:Number(match[1])-1,before:[] as string[],after:[] as string[]};
  while(i<patch.length&&!patch[i]!.startsWith("@@ ")&&!patch[i]!.startsWith("--- ")){
   const row=patch[i++]!;
   if(row.startsWith(" ")){hunk.before.push(row.slice(1));hunk.after.push(row.slice(1));}
   else if(row.startsWith("-"))hunk.before.push(row.slice(1));
   else if(row.startsWith("+"))hunk.after.push(row.slice(1));
   else if(row!==""&&!row.startsWith("\\"))throw Error("invalid patch row");
  }
  hunks.push(hunk);
 }
 changes.set(path.replaceAll("\\","/"),hunks);
}
if(changes.size!==3)throw Error("expected three candidate modules");
const loaded=new Set<string>();
Bun.plugin({name:"candidate-only-in-memory",setup(builder){
 builder.onLoad({filter:/🏛️sealed\/(?:📤️promotion|🔁️promoter|🚦️trampoline)\/🟦️\.ts$/u,namespace:"file"},args=>{
  const normalized=args.path.replaceAll("\\","/"),entry=[...changes.entries()].find(([path])=>normalized.endsWith("/"+path));
  if(!entry)return;
  const [path,hunks]=entry,source=readFileSync(args.path,"utf8"),digest=createHash("sha256").update(source).digest("hex"),applied=["27d554ba941dcc9cd8e96458ae15a1e90eb82e7ab570423abcd574a5ede86fa4","3908cf6fa05495d884430fcd38bcc16100da59b10e40c7b9b737a271df32958a","26904e8c2d0f15dd9ea127a57db4bc9f34ab9dcdfae5b509a9d3fbd85521ab44"];if(process.env.SEMIO_PROMOTION_PATCH==="refreshed-promotion-current-api-from-local.patch"&&applied.includes(digest)){loaded.add(path);return{contents:source,loader:"ts"};}const lines=source.split("\n");
  for(const hunk of [...hunks].reverse()){
   if(lines.slice(hunk.start,hunk.start+hunk.before.length).join("\n")!==hunk.before.join("\n"))throw Error("candidate base changed: "+path);
   lines.splice(hunk.start,hunk.before.length,...hunk.after);
  }
  loaded.add(path);
  return{contents:lines.join("\n"),loader:"ts"};
 });
}});
await import("./promotion-capacity-order.test.ts");
await import("./stage-demand.test.ts");
await import("./stage-holder.test.ts");
test("the promotion and trampoline candidates were loaded",()=>{
 expect([...loaded].some(path=>path.includes("/📤️promotion/"))).toBe(true);
 expect([...loaded].some(path=>path.includes("/🚦️trampoline/"))).toBe(true);
});
