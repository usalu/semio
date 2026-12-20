/** 🧾️ Only the original no-append funding scope can yield a settled contention witness. */
import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{readFileSync}from"node:fs";
import ts from"typescript";
import rows from"./no-append.json"with{type:"json"};

test("funding refusal requires original joined failed and completely settled ownership",async()=>{
 const source=ts.createSourceFile("storage.ts",readFileSync(new URL("../../../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true),fn=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="settledNativeNoAppendFundingRefusalV1");if(!fn)throw Error("funded settlement owner required");
 const script=ts.transpileModule(fn.getText(source).replace(/^export /u,"")+";return settledNativeNoAppendFundingRefusalV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{const decide=db.query("select ?1 and ?2 and not ?3 and not ?4 and ?5 and ?6 and ?7='ok' and not ?8 and not ?9 as admitted");for(const row of rows){const enrollment={},error=Error("contention"),other=Error("foreign"),refusal={cause:row.refusalSame?error:other,leaseDirectory:"/leases",resource:"native-storage:parent"};let settlement:Promise<void>|undefined;if(row.settlement==="ok")settlement=Promise.resolve();else if(row.settlement==="failed"){settlement=Promise.reject(Error("cleanup failed"));void settlement.catch(()=>{});}const scope={ordinaryJoined:row.joined,failed:row.failed,entered:row.entered,appendStarted:row.append,failure:row.failureSame?error:other,contended:refusal,settlement,physical:row.physical?{}:undefined},enrollments=new WeakMap<object,unknown>([[enrollment,scope]]),scopes=new Set(row.held?[scope]:[]),run=new Function("fundedChildEnrollments","fundedChildScopes",script)(enrollments,scopes);const got=await run(enrollment,error),oracle=decide.get(Number(row.joined),Number(row.failed),Number(row.entered),Number(row.append),Number(row.failureSame),Number(row.refusalSame),row.settlement,Number(row.physical),Number(row.held)) as {admitted:number};expect(got===refusal,row.name).toBe(Boolean(oracle.admitted));}}
 finally{db.close();}
});
