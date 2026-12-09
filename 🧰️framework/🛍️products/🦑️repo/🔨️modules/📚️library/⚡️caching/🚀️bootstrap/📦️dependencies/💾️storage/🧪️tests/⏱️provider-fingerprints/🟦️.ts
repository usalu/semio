/** ⏱️ Pins that the execution fingerprints of the declared providers cost work linear in the edges: the address of a provider path is resolved once per path, never once per edge and source or scope.
 * @see ../../🟦️.ts javascriptDependencySourceOwnerExecutionFingerprintsV1 */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {javascriptDependencySourceOwnerExecutionFingerprintsV1 as fingerprints} from "../../🟦️.ts";
import {javascriptInstallSchemaV1 as installSchema} from "../../🧱️schemas/🟦️.ts";

const sources=2000,scopes=8,edgesPerScope=2500,workspace="/w",root="/r",directory=installSchema.$defs.ManagerProtocol.const.generationDirectory;
const generations=new Map(Array.from({length:scopes},(_,index)=>["s"+index,(index.toString(16)+"a").repeat(40).slice(0,64)]));
const model={sources:Array.from({length:sources},(_,index)=>({path:"m/"+index,owner:"s"+index%scopes,slot:null,memberships:[]})),scopes:Array.from({length:scopes},(_,index)=>({scope:"s"+index,relationSha256:"r".repeat(64)}))} as never;
const provider=(index:number)=>index%2?{path:join(workspace,"m",String(index%sources)),dev:"1",ino:"1",mode:"1",manifestSha256:"m",version:"1.0.0"}:{path:join(root,directory,[...generations.values()][index%scopes]!.slice(0,20),"node_modules","p"+index),dev:"1",ino:"1",mode:"1",manifestSha256:"m",version:"1.0.0"};
const relations=Array.from({length:scopes},(_,scope)=>({source:"m/"+scope,memberScope:"s"+scope,ownerScope:"s"+scope,manifestSha256:"x",edges:Array.from({length:edgesPerScope},(_,edge)=>({name:"p"+edge,kind:"dependencies",range:"*",provider:provider(scope*edgesPerScope+edge)}))}));

test("the execution fingerprints address every provider by source or generation and cost linear work in the edges",()=>{
 const started=performance.now(),rows=fingerprints(workspace,root,model,generations,"z".repeat(64),relations as never),wall=performance.now()-started;
 expect(rows.map(row=>row.scope)).toEqual(Array.from({length:scopes},(_,index)=>"s"+index));
 const first=relations[0]!,address=(index:number)=>{const row=provider(index),source=(model as any).sources.find((source:any)=>join(workspace,source.path)===row.path);if(source)return{kind:"source",path:source.path,owner:source.owner,generation:generations.get(source.owner)};for(const[scope,generation]of generations){const stage=join(root,directory,generation.slice(0,20)),suffix=row.path.slice(stage.length+1);if(row.path.startsWith(stage+"/"))return{kind:"generation",scope,generation,path:suffix||"."};}throw Error("address");};
 const expected=createHash("sha256").update(JSON.stringify([installSchema.$defs.SourceOwnerExecutionProtocol.const.profile,"z".repeat(64),"r".repeat(64),[{source:first.source,owner:first.ownerScope,manifestSha256:first.manifestSha256,edges:first.edges.map((edge,edgeIndex)=>({name:edge.name,kind:edge.kind,range:edge.range,provider:{address:address(edgeIndex),manifestSha256:"m",version:"1.0.0"}}))}]])).digest("hex");
 expect(rows[0]!.sha256).toBe(expected);
 expect(wall).toBeLessThan(2000);
});
