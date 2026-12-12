import {test,expect} from "bun:test";
import {plugin} from "bun";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve,join} from "node:path";
import {createHash} from "node:crypto";
const dir=import.meta.dir,w=JSON.parse(readFileSync(join(dir,"cas-deadline-test-witness.json"),"utf8")),path=resolve(w.path),before=readFileSync(path,"utf8"),patch=readFileSync(join(dir,"cas-deadline-test.patch"),"utf8"),digest=(value:string)=>createHash("sha256").update(value).digest("hex");
if(digest(before)!==w.before||digest(patch)!==w.patchSha256)throw Error("test source changed");
const old=before.split(/(?<=\n)/u),lines=patch.split(/(?<=\n)/u),out:string[]=[];let i=2,pos=0;
while(i<lines.length&&lines[i]){const m=lines[i]!.match(/^@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@/u);if(!m)throw Error("invalid test patch");const at=Number(m[1])-1;out.push(...old.slice(pos,at));pos=at;i++;while(i<lines.length&&[" ","+","-"].includes(lines[i]![0]!)){const op=lines[i]![0],value=lines[i]!.slice(1);if(op!=="+"){if(old[pos]!==value)throw Error("test preimage changed");pos++;}if(op!=="-")out.push(value);i++;}}
out.push(...old.slice(pos));const after=out.join("");if(digest(after)!==w.after)throw Error("test postimage changed");
plugin({name:"isolated-deadline-test",setup(build){build.onLoad({filter:/content-retry\/🟦️\.ts$/u},args=>({contents:args.path===path?after:readFileSync(args.path,"utf8"),loader:"ts"}));}});
test("neutral deadline vector matches independent listener oracle",()=>{const v=JSON.parse(readFileSync(join(dir,"deadline-release-vectors.json"),"utf8")),db=new Database(":memory:"),row=db.query("select ?1 as adds, ?1 as removes, ?2 as name, ?3 as message").get(v.requests,v.childAbortName,v.childAbortMessage);db.close();expect(row).toEqual({adds:v.expectedParentAdds,removes:v.expectedParentRemoves,name:v.childAbortName,message:v.childAbortMessage});});
await import(path);
