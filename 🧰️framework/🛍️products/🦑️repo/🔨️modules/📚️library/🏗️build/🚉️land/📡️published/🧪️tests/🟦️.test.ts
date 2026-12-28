/** 🧪️ A landing is published only when the journal of the replica holds its content; the same cases are judged by the Python twin `🐍️.py`.
 * @see ../🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {compileIgnoreV1,sharedV1} from "../../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import {readLandPolicyV1} from "../../🟦️.ts";
import {landAwaitPublishedV1,landPublicationV1,landPublishMarkV1} from "../🟦️.ts";
import fixtures from "../🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";

const scratch:string[]=[],temp=():string=>{const path=mkdtempSync(join(tmpdir(),"land-published-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const hash=(text:string):string=>createHash("sha256").update(text).digest("hex");
type Case=(typeof fixtures.cases)[number];
const judged=(row:Case)=>{const ignore=compileIgnoreV1(row.gitignore),live=row.live as unknown as Record<string,string|null>;return landPublicationV1({entries:row.entries as never,events:row.events as never,held:new Set(Object.keys(row.held)),live:path=>live[path]??null,shared:path=>sharedV1(path,false,ignore)});};

test("the fixtures follow their schema and every case has its verdict",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixtures)).toBe(true);
 for(const row of fixtures.cases)expect(judged(row),row.name).toEqual(row.expected as never);
});

test("Python judges the same cases the same way",()=>{
 const ran=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(ran.status,ran.stderr).toBe(0);
 const verdicts=JSON.parse(ran.stdout) as unknown[];
 expect(verdicts).toEqual(fixtures.cases.map(judged));
});

test("the wait ends with the publication, at its bound and when cancelled, and a checkout without a replica has none",async()=>{
 const root=temp(),store=temp(),segments=join(store,"v1","origins","me","segments"),limits={...readLandPolicyV1(),publication:{timeoutMilliseconds:100,pollMilliseconds:10,progressMilliseconds:1}};
 expect(await landPublishMarkV1(root)).toBeUndefined();
 mkdirSync(join(root,".cache","f"),{recursive:true});mkdirSync(segments,{recursive:true});
 writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({storeRoot:store}));
 writeFileSync(join(root,"a.ts"),"new\n");
 const mark=(await landPublishMarkV1(root))!,entries=[{path:"a.ts",op:"write" as const,base:hash("old\n"),after:hash("new\n")}];
 let at=0;
 const clock={now:()=>at,sleep:async(milliseconds:number)=>{at+=milliseconds;}},reports:number[]=[];
 expect((await landAwaitPublishedV1(root,entries,mark,{...clock,report:count=>reports.push(count)},limits)).pending).toEqual([{path:"a.ts",reason:"unpublished"}]);
 expect([at,reports.length>0]).toEqual([100,true]);
 const cancel=new AbortController();cancel.abort();
 expect((await landAwaitPublishedV1(root,entries,mark,{...clock,signal:cancel.signal},limits)).pending.length).toBe(1);
 const line=JSON.stringify({version:1,hlc:"1798000000000-000000-me",operation:"put",path:"a.ts",sha256:hash("new\n"),bytes:4,executable:false,kind:"file",base:hash("old\n")})+"\n";
 writeFileSync(join(segments,"000000000000.jsonl"),line);
 writeFileSync(join(store,"v1","origins","me","head.json"),JSON.stringify({version:1,segment:0,bytes:Buffer.byteLength(line),events:1,hlc:"1798000000000-000000-me"}));
 expect((await landAwaitPublishedV1(root,entries,mark,clock,limits)).published).toEqual(["a.ts"]);
});
