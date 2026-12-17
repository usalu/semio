import{test,expect}from"bun:test";
import corpus from"./🔣️.json";
import probe from"./🔣️probe.json";
import{readFileSync}from"node:fs";
import ts from"typescript";
import{Database}from"bun:sqlite";
import{nativeStorageOwnerAllocationV1}from"../🟦️.ts";

const rows=(names:string[])=>names.map(name=>name==="a"?corpus.held[0]!:name==="a2"?{...corpus.held[0]!,id:"dddddddddddddddddddddddddddddddd"}:corpus.held[1]!).concat([corpus.held[1]!]) as never[];

test("a quote of a retired generation is its own stale refusal, any other disagreement stays a defect",()=>{
 for(const row of corpus.cases){
  const request={version:1 as const,owner:corpus.owner,kind:corpus.kind as "artifact-publication",bytes:corpus.bytes,...(row.expected===null?{}:{expectedAllocation:row.expected})};
  let outcome:string;
  try{outcome=((found)=>found?"selected:"+found.id:"none")(nativeStorageOwnerAllocationV1(rows(row.owners),request));}
  catch(error){outcome=(error as{key:string}).key==="native-build.storage.original-native-owner-allocation-is-retired"?"retired":/ambiguous/u.test((error as Error).message)?"ambiguous":"disagrees";expect((error as{code:string}).code,row.id).toBe(outcome==="retired"?"stale":outcome==="ambiguous"?"failed":"invalid");}
  expect(outcome,row.id).toBe(row.outcome);
 }
});

test("a writer learns of a retired generation by an answer, never by a refusal inside the operation",async()=>{
 const text=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("storage.ts",text,ts.ScriptTarget.Latest,true),node=tree.statements.find(row=>ts.isFunctionDeclaration(row)&&row.name?.text==="nativeStorageOwnerRetiredV1");if(!node)throw Error("Actual retired owner probe required");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return nativeStorageOwnerRetiredV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,db=new Database(":memory:");
 try{for(const row of probe.cases){
  const control={},custody={read:async(actual:unknown,run:Function)=>{expect(actual).toBe(control);return run({allocations:row.rows.map(owner=>({owner}))});}},port={withOperation:async(actual:unknown,run:Function)=>{expect(actual).toBe(control);return run(control);}},ask=new Function("storageCustodyV1",code)(async()=>custody);
  const answer=await ask({policy:{},control,port,owner:probe.owner}),reference=db.query("select count(*)=0 retired from json_each(?1) where value=?2").get(JSON.stringify(row.rows),probe.owner)as{retired:number};
  expect(answer,row.id).toBe(row.retired);expect(Number(answer),row.id).toBe(reference.retired);
 }}finally{db.close();}
});
