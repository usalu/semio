import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import fixture from "./manual-existing.json" with {type:"json"};

test("manual Rust retirement opens the existing macOS image without a new reservation",async()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),file=ts.createSourceFile("reset.ts",source,ts.ScriptTarget.Latest,true),node=file.statements.find(value=>ts.isFunctionDeclaration(value)&&value.name?.text==="openManualRetirementImageV1");expect(node).toBeDefined();if(!node)return;
 const code=ts.transpileModule(node.getText(file).replace(/^export /u,"")+";return openManualRetirementImageV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");try{for(const row of fixture){const calls:string[]=[],options={control:{}},bindings={process:{platform:row.platform},openExistingNativePlatformImageV1:async(actual:any,mode:string)=>{expect(actual).toBe(options);expect(mode).toBe("maintenance");calls.push("existing");return {};},openRepositoryCachePartitionV1:async(w:string,id:string,c:any)=>{expect([w,id,c]).toEqual(["/repo",row.profile,options.control]);calls.push("ordinary");return {};}};await new Function(...Object.keys(bindings),code)(...Object.values(bindings))("/repo",row.profile,options);expect(calls).toEqual([row.expected]);const oracle=db.query("select case when ?1='darwin' and ?2='rust' then 'existing' else 'ordinary' end route").get(row.platform,row.profile) as {route:string};expect(calls[0]).toBe(oracle.route);}}finally{db.close();}
});

test("reset progress distinguishes image opening from charge recovery",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf('await progress("opening")'),opened=source.indexOf('await progress("opened")',start),reservation=source.indexOf('repositoryCacheStoreReservationV1(',opened);expect(start).toBeGreaterThan(0);expect(opened).toBeGreaterThan(start);expect(reservation).toBeGreaterThan(opened);
});
