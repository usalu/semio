import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {GREEN_CONTRACTS_V1,greenContractDigestV1} from "../../🟦️.ts";
import {greenAcceptedDigestsV1,greenWitnessReadV1,greenWitnessesWriteV1} from "../🟦️.ts";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const temporary=():string=>{const root=mkdtempSync(join(tmpdir(),"green-witness-"));roots.push(root);return root;};
const facts=GREEN_CONTRACTS_V1.find(row=>row.kind==="facts")!,triple="darwin-arm64";
const embedded=JSON.stringify({definitions:{Request:{type:"object",required:["store"],properties:{store:{enum:["shared","isolated"]}}}}});
const additive=JSON.stringify({definitions:{Request:{type:"object",required:["store"],properties:{store:{enum:["shared","isolated"]},hold:{const:true}}}}});
const behavioural=JSON.stringify({definitions:{Request:{type:"object",required:["store"],properties:{store:{enum:["shared","isolated","remote"]}}}}});
const checkout=(text:string):string=>{const root=temporary(),file=join(root,...facts.path.split("/"));mkdirSync(join(file,".."),{recursive:true});writeFileSync(file,text);return root;};
const digestOf=(text:string):string=>greenContractDigestV1("facts",text)!;
const receipts=[{contracts:{[facts.path]:digestOf(embedded)}}];

test("a witnessed older contract that the binary still reads is accepted, one that changed behaviour is not",()=>{
 const store=temporary();
 expect(greenWitnessesWriteV1(store,triple,[{path:facts.path,digest:digestOf(embedded),text:embedded}])).toBe(1);
 const need=(text:string)=>({[facts.path]:digestOf(text)});
 expect(greenAcceptedDigestsV1({root:checkout(additive),storeRoot:store,triple,receipts,need:need(additive)})).toEqual({[facts.path]:[digestOf(embedded)]});
 expect(greenAcceptedDigestsV1({root:checkout(behavioural),storeRoot:store,triple,receipts,need:need(behavioural)})).toEqual({});
 expect(greenAcceptedDigestsV1({root:checkout(embedded),storeRoot:store,triple,receipts,need:need(embedded)}),"an equal digest needs no witness").toEqual({});
});

test("a receipt without a witness, a witness of another text and a missing store accept nothing",()=>{
 const store=temporary(),live=checkout(additive),need={[facts.path]:digestOf(additive)};
 expect(greenAcceptedDigestsV1({root:live,storeRoot:store,triple,receipts,need})).toEqual({});
 expect(greenWitnessesWriteV1(store,triple,[{path:facts.path,digest:digestOf(embedded),text:behavioural}]),"a text that does not hash to the digest is never filed").toBe(0);
 mkdirSync(join(store,"v1","fleet","green",triple,"witness"),{recursive:true});
 writeFileSync(join(store,"v1","fleet","green",triple,"witness",digestOf(embedded)+".json"),behavioural);
 expect(greenWitnessReadV1(store,triple,facts.path,digestOf(embedded)),"a planted file is verified by its digest").toBeUndefined();
 expect(greenAcceptedDigestsV1({root:live,storeRoot:store,triple,receipts,need})).toEqual({});
 expect(greenAcceptedDigestsV1({root:live,storeRoot:undefined,triple,receipts,need})).toEqual({});
});

test("filing is idempotent and keeps what is there",()=>{
 const store=temporary(),row={path:facts.path,digest:digestOf(embedded),text:embedded};
 expect(greenWitnessesWriteV1(store,triple,[row])).toBe(1);
 expect(greenWitnessesWriteV1(store,triple,[row])).toBe(0);
 expect(readdirSync(join(store,"v1","fleet","green",triple,"witness"))).toEqual([digestOf(embedded)+".json"]);
 expect(greenWitnessReadV1(store,triple,facts.path,digestOf(embedded))).toBe(embedded);
});
