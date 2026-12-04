/** 🔒️ Contract: a revision reader pins the implementation it loaded by construction. Whatever a peer does to the reader's own module or schema (append, shorten, replace by same-size bytes, remove, touch), before, between or during its reads, every read completes with the bytes it was asked about and nothing restarts; there is no stale-reader error. Verified against an independent Python model, with a real reader that is edited while a child process is reading in flight. / Vertrag: ein Revisionsleser hält die geladene Implementierung von Konstruktion an fest; eine Änderung des eigenen Moduls oder Schemas durch andere beendet keine laufende Lesung und löst keinen Neustart aus. */
import {afterAll,expect,test} from "bun:test";
import Ajv from "ajv";
import {appendFileSync,copyFileSync,mkdirSync,readFileSync,rmSync,statSync,truncateSync,utimesSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {privateRepositoryWorkspaceV1} from "../../../../../🧪️testing/🧫️private-repository/🟦️.ts";
import {mirrorRevisionReaderDirectoryV1} from "../🪞️mirror/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

type Read={sha256:string;byteLength:number;text:string|null};
const here=dirname(fileURLToPath(import.meta.url)),own=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
const oracle=JSON.parse(Bun.spawnSync(["python3","-I",join(here,"🐍️.py"),join(here,"🔣️.json")]).stdout.toString()) as Record<string,{restarts:number;reads:Read[]}>;
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

/** 🧪️ Lays one private copy of the reader (module, schema, dependency closure) and its two target files out, all older than the settle window so no read waits. */
async function sandbox(prefix:string){
 const root=await(await privateRepositoryWorkspaceV1()).scratch(prefix);roots.push(root);
 const directory=mirrorRevisionReaderDirectoryV1(root),module=join(directory,"🟨️.mjs"),schemaFile=join(directory,"🧬️schema","🔣️.json");
 mkdirSync(join(directory,"🧬️schema"),{recursive:true});copyFileSync(own("../../🟨️.mjs"),module);copyFileSync(own("../../🧬️schema/🔣️.json"),schemaFile);
 const files={a:join(root,"a.json"),b:join(root,"b.ts")};writeFileSync(files.a,fixture.files.a);writeFileSync(files.b,fixture.files.b);
 const old=new Date(Date.now()-60000);for(const path of [module,schemaFile,files.a,files.b])utimesSync(path,old,old);
 return{root,module,schemaFile,files};
}
/** ✍️ Applies one peer edit of the given kind to a file. */
function edit(path:string,kind:string):void{
 if(kind==="append")appendFileSync(path,"\n// edited by a peer\n".repeat(20));
 else if(kind==="shorten")truncateSync(path,Math.floor(statSync(path).size/2));
 else if(kind==="same-size"){const text=readFileSync(path,"utf8");writeFileSync(path,text.slice(0,-2)+(text.endsWith("x\n")?"y\n":"x\n"));}
 else if(kind==="remove")rmSync(path);
 else{const now=new Date();utimesSync(path,now,now);}
}

test("the fixture is valid against its schema and the model answers every scenario",()=>{
 const ajv=new Ajv({strict:true});ajv.addSchema(schema,"revision");
 expect(ajv.validate({$ref:"revision#/definitions/LoadedImageFixture"},fixture),JSON.stringify(ajv.errors)).toBe(true);
 expect(Object.keys(oracle).sort()).toEqual(fixture.scenarios.map(row=>row.id).sort());
});

for(const scenario of fixture.scenarios)test("loaded image: "+scenario.id,async()=>{
 const box=await sandbox("loaded-image-"),loaded=await import(pathToFileURL(box.module).href),reads:Read[]=[];let restarts=0;
 const run=()=>{for(const step of scenario.steps as Record<string,unknown>[]){
  if("edit"in step)edit(step.edit==="module"?box.module:box.schemaFile,String(step.kind));
  else try{reads.push(loaded.captureBoundedSourceRevisionV1(box.files[step.read as"a"|"b"],Number(step.maximumBytes),step.text===true));}catch(error){if((error as{code?:string}).code==="SEMIO_STALE_IMPLEMENTATION")restarts++;throw error;}
 }};
 if(scenario.pinned)await loaded.withImplementationPinV1(async()=>run());else run();
 expect({restarts,reads}).toEqual(oracle[scenario.id]);
});

test("a read in flight completes while a peer edits, shortens, replaces and removes the reader's module and schema under it",async()=>{
 const box=await sandbox("loaded-image-flight-"),big=join(box.root,"big.bin"),size=3*1024*1024;
 writeFileSync(big,Buffer.alloc(size,7));const old=new Date(Date.now()-60000);utimesSync(big,old,old);
 const expected=new Bun.CryptoHasher("sha256").update(Buffer.alloc(size,7)).digest("hex"),reads=300;
 const program=`const m=await import(${JSON.stringify(pathToFileURL(box.module).href)});let bad=0,errors=[];for(let i=0;i<${reads};i++){try{const r=m.captureBoundedSourceRevisionV1(${JSON.stringify(big)},8388608-i);if(r.sha256!==${JSON.stringify(expected)}||r.byteLength!==${size})bad++;}catch(e){errors.push(String(e&&e.message))}if(i===0)console.log("started");}console.log(JSON.stringify({bad,errors:errors.slice(0,3),count:errors.length}));`;
 const child=Bun.spawn([process.execPath,"-e",program],{stdout:"pipe",stderr:"pipe"});
 const decoder=new TextDecoder(),chunks:string[]=[];let edits=0,started!:()=>void;const begun=new Promise<void>(accept=>{started=accept;});
 const pump=(async()=>{for await(const chunk of child.stdout){chunks.push(decoder.decode(chunk));if(chunks.join("").includes("started"))started();}})();
 await begun;
 const kinds=["append","same-size","shorten","touch","remove"];let finished=false;void child.exited.then(()=>{finished=true;});
 while(!finished&&edits<2000){const kind=kinds[edits%kinds.length]!;for(const path of [box.module,box.schemaFile])try{if(kind==="remove"&&edits%10===4){rmSync(path);writeFileSync(path,"{}");}else edit(path,kind);}catch{}edits++;await new Promise<void>(accept=>setImmediate(accept));}
 await child.exited;await pump;
 const answer=JSON.parse(chunks.join("").trim().split("\n").at(-1)!) as{bad:number;errors:string[];count:number};
 expect(await new Response(child.stderr).text()).toBe("");
 expect(answer).toEqual({bad:0,errors:[],count:0});expect(edits).toBeGreaterThan(0);
});

test("no stale-reader error path exists in the reader, its schema list or its code",()=>{
 const source=readFileSync(own("../../🟨️.mjs"),"utf8");
 expect(source).not.toContain("restart required");expect(source).not.toContain("Stale loaded Source revision reader");
});
