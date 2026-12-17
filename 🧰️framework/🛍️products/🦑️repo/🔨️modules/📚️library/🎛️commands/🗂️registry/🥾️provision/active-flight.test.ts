import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {join} from "node:path";
import ts from "typescript";
import cases from "./active-flight.json";
import schema from "./active-flight.schema.json";
import Ajv from "ajv";
const valid=new Ajv({strict:true}).compile(schema);

function owner(){
 const source=ts.createSourceFile("provision.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),names=["awaitDependencyFlightV1","ensureRootDependenciesV1"],nodes=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));if(nodes.length!==2)throw Error("Active flight owner missing");
 const js=ts.transpileModule(nodes.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return ensureRootDependenciesV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const ensured=new WeakMap(),jobs:{signal:AbortSignal;resolve:()=>void;reject:(reason:unknown)=>void}[]=[],binding={key:"exact",source:"source"};let changed=false;
 const ports={ensured,dependencyFlightBindingV1:()=>changed?{key:"changed",source:"changed"}:binding,dependencyProvisionPortsV1:{},provisionRootDependenciesV1:(_root:unknown,_registry:unknown,_command:unknown,signal:AbortSignal)=>new Promise<void>((resolve,reject)=>jobs.push({signal,resolve,reject}))};
 const ensure=new Function(...Object.keys(ports),js)(...Object.values(ports));return {ensure,jobs,changed:()=>{changed=true;}};
}

test.each(cases)("$case", async row=>{
 const {ensure,jobs,changed}=owner(),registry={},ports={},first=new AbortController(),second=new AbortController();let firstDone=false;using db=new Database(":memory:");
 expect(valid(cases)).toBe(true);const oracle=db.query("select case when ?1='changed' then 'refused' when ?1='undefined-error' then 'rejected' else 'settled' end outcome").get(row.action) as {outcome:string};expect(oracle.outcome).toBe(row.outcome);
 const a=ensure("/repo",registry,"build",first.signal,{},ports);void a.then(()=>{firstDone=true;},()=>{firstDone=true;});const b=ensure("/repo",registry,"build",second.signal,{},ports);expect(jobs).toHaveLength(1);
 if(row.action==="one-cancel"){first.abort(Error("first"));await expect(a).rejects.toThrow("first");expect(jobs[0]!.signal.aborted).toBe(false);jobs[0]!.resolve();await b;}
 else if(row.action==="last-cancel"){first.abort(Error("first"));await expect(a).rejects.toThrow("first");second.abort(Error("last"));await Promise.resolve();expect(jobs[0]!.signal.aborted).toBe(true);let lastDone=false;void b.catch(()=>{lastDone=true;});await Promise.resolve();expect(lastDone).toBe(false);jobs[0]!.resolve();await expect(b).rejects.toThrow("last");}
 else if(row.action==="drain"){first.abort(Error("first"));await expect(a).rejects.toThrow("first");second.abort(Error("last"));const settled=b.catch(()=>{}),next=ensure("/repo",registry,"build",new AbortController().signal,{},ports);await Promise.resolve();expect(jobs).toHaveLength(1);jobs[0]!.resolve();await settled;for(let i=0;i<8&&jobs.length<2;i++)await Promise.resolve();expect(jobs).toHaveLength(2);jobs[1]!.resolve();await next;}
 else if(row.action==="changed"){const settled=Promise.allSettled([a,b]);changed();jobs[0]!.resolve();const results=await settled;expect(results.every(result=>result.status==="rejected"&&String(result.reason).includes("inputs changed"))).toBe(true);}
 else if(row.action==="undefined-error"){const settled=Promise.allSettled([a,b]);jobs[0]!.reject(undefined);const results=await settled;expect(results.every(result=>result.status==="rejected"&&result.reason===undefined)).toBe(true);}
 else{jobs[0]!.resolve();await Promise.all([a,b]);const next=ensure("/repo",registry,"build",new AbortController().signal,{},ports);expect(jobs).toHaveLength(2);jobs[1]!.resolve();await next;}
 expect(firstDone).toBe(true);
});

test("flight binding uses exact source inputs and stable environment ordering",()=>{
 const tree=ts.createSourceFile("provision.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),node=tree.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="dependencyFlightBindingV1");if(!node)throw Error("Dependency binding missing");
 const js=ts.transpileModule(node.getText(tree)+";return dependencyFlightBindingV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 let python="one",source="a".repeat(64),stampPresent=true,changed=false;const stat={dev:1n,ino:2n,mode:3n,size:3n,nlink:1n,mtimeNs:4n,ctimeNs:5n};
 const ports={realpathSync:()=>"/repo",process,join,createHash,lstatSync:()=>({...stat,ctimeNs:changed?9n:5n}),withArtifactReadFileSyncV1:(path:string,_check:Function,read:Function)=>{const bytes=Buffer.from(path.endsWith("pyproject.toml")?python:"one");return read({stat:()=>stat,read:(out:Buffer,offset:number,length:number,position:number)=>bytes.copy(out,offset,position,position+length)});}};
 const bind=new Function(...Object.keys(ports),js)(...Object.values(ports)),store={stamp:{key:()=>stampPresent?{key:"b".repeat(64),source}:undefined}};
 const a=bind("/repo","build",{A:"1",B:"2"},store,["en"]),b=bind("/repo","build",{B:"2",A:"1"},store,["en"]);expect(a).toEqual(b);expect(bind("/repo","other",{A:"1",B:"2"},store,["en"])).toEqual(a);
 python="two";expect(bind("/repo","build",{A:"1",B:"2"},store,["en"]).key).not.toBe(a.key);python="one";source="c".repeat(64);expect(bind("/repo","build",{A:"1",B:"2"},store,["en"]).key).not.toBe(a.key);
 source="a".repeat(64);changed=true;expect(bind("/repo","build",{},store,["en"])).toBeUndefined();changed=false;stampPresent=false;expect(bind("/repo","build",{},store,["en"])).toBeUndefined();
});
