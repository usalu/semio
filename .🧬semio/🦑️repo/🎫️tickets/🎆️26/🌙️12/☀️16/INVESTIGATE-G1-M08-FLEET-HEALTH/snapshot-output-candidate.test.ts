import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
const patch=readFileSync(join(import.meta.dir,"🗑️generated/snapshot-output-candidate.patch"),"utf8").split("\n");
const hunks:{start:number;before:string[];after:string[]}[]=[];
for(let i=0;i<patch.length;){
 const line=patch[i++]!;if(!line.startsWith("@@ "))continue;
 const match=/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u.exec(line);if(!match)throw Error("invalid hunk");
 const h={start:Number(match[1])-1,before:[] as string[],after:[] as string[]};
 while(i<patch.length&&!patch[i]!.startsWith("@@ ")){const row=patch[i++]!;if(row.startsWith(" ")){h.before.push(row.slice(1));h.after.push(row.slice(1));}else if(row.startsWith("-"))h.before.push(row.slice(1));else if(row.startsWith("+"))h.after.push(row.slice(1));else if(row!==""&&!row.startsWith("\\"))throw Error("invalid patch row");}
 hunks.push(h);
}
let loaded=false;
Bun.plugin({name:"snapshot-output-candidate",setup(builder){builder.onLoad({filter:/📸️snapshot\/🎯️source\/🟦️\.ts$/u,namespace:"file"},args=>{
 const source=readFileSync(args.path,"utf8"),lines=source.split("\n");
 if(["5c2efdb34ccc7579f854d38ccee543af7418f2b67bb877c45d2fa597a98ad5c0","5915d50ba0f73aa6aa8e0b61146b1a9a4ea83ba047df52981dcc655d5a919370"].includes(createHash("sha256").update(source).digest("hex"))){loaded=true;return{contents:source,loader:"ts"};}
 for(const h of [...hunks].reverse()){if(lines.slice(h.start,h.start+h.before.length).join("\n")!==h.before.join("\n"))throw Error("candidate source changed");lines.splice(h.start,h.before.length,...h.after);}
 loaded=true;return{contents:lines.join("\n"),loader:"ts"};
});}});
await import("./snapshot-output-mode.test.ts");
test("candidate module was loaded",()=>expect(loaded).toBe(true));
