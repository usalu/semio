import{expect}from"bun:test";
import{runToolSyncV1}from"../../../../🧰️tools/🏃️run/🟦️.ts";
import{defineTestAdapter}from"@semio-tech/framework/test/adapter";
import{readFileSync}from"node:fs";
import{createRequire}from"node:module";
import corpus from"../🧫️fixtures/📂️descriptors.json";
import schema from"../../🧬️schema/📂️descriptors.json";
import{PhysicalLockErrorV1}from"../../🟦️.ts";
import{retainPhysicalDescriptorV1,type PhysicalDescriptorPortsV1}from"../../🟦️.ts";

function descriptorFailuresCloseOnce(){
 const require=createRequire(import.meta.url),source=new URL("../../🟦️.ts",import.meta.url);
 expect(new(require("ajv").default)({strict:true}).validate(schema,corpus)).toBe(true);
 const projection:{id:string;opened:number;closed:number;retained:number}[]=[];
 for(const row of corpus.cases){
  const ts=require("typescript"),tree=ts.createSourceFile(source.pathname,readFileSync(source,"utf8"),ts.ScriptTarget.Latest,true),events:{kind:string;fd:number}[]=[],held:{fd:number;path:string;dev:number;ino:number}[]=[],fault=(phase:string)=>{if(row.failure===phase)throw Error("fault:"+phase);},stat={dev:1,ino:2,size:4,nlink:1,mtimeMs:3,ctimeMs:4,isFile:()=>row.failure!=="identity",isSymbolicLink:()=>false};let stats=0;
  if(row.failure==="retain")Object.defineProperty(held,"push",{value:()=>{fault("retain");}});
  const parameters={openSync:()=>{fault("open");events.push({kind:"open",fd:17});return 17;},closeSync:(fd:number)=>events.push({kind:"close",fd}),constants:{O_RDONLY:1,O_RDWR:2,O_NOFOLLOW:4},fstatSync:()=>{fault(stats++===0?"before":"after");return row.failure==="mutated"&&stats>1?{...stat,ino:3}:stat;},lstatSync:()=>{fault("named");return stat;},PhysicalLockErrorV1};
  const implementation=(path:string,rows:typeof held)=>retainPhysicalDescriptorV1(path,rows,parameters as unknown as PhysicalDescriptorPortsV1);let error:string|null=null;
  try{implementation("fixture:descriptor",held);}catch(cause){error=(cause as Error).message;}
  const actual={opened:events.filter(event=>event.kind==="open").length,closed:events.filter(event=>event.kind==="close").length,retained:held.length,error,digest:null};expect(actual,row.owner+":"+row.failure).toEqual(row.expected);projection.push({id:row.owner+":"+row.failure,opened:actual.opened,closed:actual.closed,retained:actual.retained});
  expect(events.every(event=>event.fd===17)).toBe(true);expect(actual.closed+actual.retained).toBe(actual.opened);
  const owner=tree.statements.find((node:any)=>ts.isFunctionDeclaration(node)&&node.name?.text==="createPosixPhysicalLockBackendV1");expect(owner.getText(tree)).toContain("retainPhysicalDescriptorV1(path,held)");
 }
 return projection;
}

function python(source:string,input:unknown):unknown{
 const run=runToolSyncV1("python",["-I","-c",source,JSON.stringify(input)],{encoding:"utf8",caller:import.meta.url,timeout:20000});
 if(run.status!==0)throw Error("Python oracle failed: "+run.stderr.toString());
 return JSON.parse(run.stdout.toString());
}

const LEDGER_ORACLE=`import json,sqlite3,sys
db=sqlite3.connect(":memory:")
rows=json.loads(sys.argv[1])
out=[]
for row in rows:
    opened,retained,closed=db.execute("SELECT CASE WHEN ?2='open' THEN 0 ELSE 1 END,CASE WHEN ?1='physical' AND ?2='none' THEN 1 ELSE 0 END,CASE WHEN ?2='open' OR (?1='physical' AND ?2='none') THEN 0 ELSE 1 END",(row["owner"],row["failure"])).fetchone()
    out.append({"id":row["owner"]+":"+row["failure"],"opened":opened,"closed":closed,"retained":retained})
print(json.dumps(out))`;

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "descriptor-failures-close-once-before-ownership":{
  subject:async()=>({projection:descriptorFailuresCloseOnce()}),
  oracle:async()=>({projection:python(LEDGER_ORACLE,corpus.cases.map(row=>({owner:row.owner,failure:row.failure})))}),
 },
}});
