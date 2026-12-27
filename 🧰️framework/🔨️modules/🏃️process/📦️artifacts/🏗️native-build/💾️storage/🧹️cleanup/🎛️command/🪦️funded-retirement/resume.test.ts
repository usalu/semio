import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {isDeepStrictEqual} from "node:util";
import ts from "typescript";
import cases from "./🔣️resume.json" with {type:"json"};

test.each(cases)("funded resume: $name",async row=>{
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="resumePersistentNativeFundedChildV1");if(!owner)throw Error("Mounted funded resume missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return resumePersistentNativeFundedChildV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,cleanup={},enrollment={},request={directory:"/child"},parent={},control={},options={control},allocation={id:"a",phase:row.kind==="premature"||row.kind==="lost"?"retiring":"committed"},intent={phase:row.kind==="premature"?"prepared":"absent",request,allocation:{id:row.kind==="wrong"?"b":"a",phase:"committed"}},scopes=new WeakMap(),events:string[]=[];
 const ports={loadFundedRetirementV1:async()=>{},withPersistentFundedRetirementCustodyV1:async(_p:unknown,_o:unknown,_c:unknown,_e:unknown,_r:unknown,_phase:unknown,run:Function)=>run(()=>{},control,()=>{if(row.kind==="loan")throw Error("loan");return {}; }),readFundedRetirementIntentV1:async()=>row.kind==="present"||row.kind==="bare"||row.kind==="lost"?null:intent,lstatSync:()=>row.kind==="bare"?undefined:{isDirectory:()=>true,isSymbolicLink:()=>false},readNativeStorageChildRetirementAllocationV1:()=>allocation,isDeepStrictEqual,continuePersistentFundedRetirementV1:async(i:object)=>{events.push("continue");return i;},persistentFundedRetirementCompletions:scopes};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");const oracle=db.query("select case when ?1='present' then 'present' when ?1='done' then 'done' else 'refuse' end verdict").get(row.kind) as {verdict:string};
 if(oracle.verdict==="refuse")await expect(run(parent,options,cleanup,enrollment,request,row.kind==="premature"||row.kind==="lost"?"retiring":"committed")).rejects.toThrow();else{const result=await run(parent,options,cleanup,enrollment,request,"committed");if(oracle.verdict==="present")expect(result).toBe("present");else{expect(result).not.toBe("present");expect(scopes.has(result)).toBe(true);expect(events).toEqual(["continue"]);}}
});
