import {expect,test} from "bun:test";
import Ajv from "ajv";
import jsonpatch from "fast-json-patch";
import fixture from "./🔀️two-peer.json";

const schema={type:"object",required:["base","scenarios"],properties:{base:{type:"object",required:["stockId","stockLabel","steps"],properties:{steps:{type:"array",items:{type:"object",required:["id","label","input","enabled","measure"]}}}},scenarios:{type:"array",minItems:3,items:{type:"object",required:["name","alice","bob","conflict","expected"],properties:{conflict:{type:"boolean"},alice:{type:"array",minItems:1},bob:{type:"array",minItems:1}}}}}};
type Step={id:string;label:string;input:string;enabled:boolean;measure:unknown};
type Doc={stockId:string;stockLabel:string;steps:Step[]};
type Op={op:string;[key:string]:unknown};
const patch=(doc:Doc,op:Op)=>{
 if(op.op==="createStep")return jsonpatch.applyOperation(doc,{op:"add",path:`/steps/${Math.min(op.index as number,doc.steps.length)}`,value:op.step}).newDocument;
 if(op.op==="changeStockLabel")return jsonpatch.applyOperation(doc,{op:"replace",path:"/stockLabel",value:op.label}).newDocument;
 const at=doc.steps.findIndex(step=>step.id===op.id),field=op.op==="renameStep"?"label":"enabled";
 return jsonpatch.applyOperation(doc,{op:"replace",path:`/steps/${at}/${field}`,value:op.op==="renameStep"?op.label:op.enabled}).newDocument;
};
const fold=(ops:Op[])=>ops.reduce((doc,op)=>patch(doc,op),jsonpatch.deepClone(fixture.base) as Doc);
const interleavings=(a:Op[],b:Op[]):Op[][]=>!a.length?[b]:!b.length?[a]:[...interleavings(a.slice(1),b).map(rest=>[a[0]!,...rest]),...interleavings(a,b.slice(1)).map(rest=>[b[0]!,...rest])];

test("two-peer scenarios are well-formed",()=>{expect(new Ajv().validate(schema,fixture)).toBe(true);});

for(const scenario of fixture.scenarios)test(`every hub order of ${scenario.name} folds to one state (fast-json-patch oracle)`,()=>{
 const results=interleavings(scenario.alice as Op[],scenario.bob as Op[]).map(order=>fold(order));
 if(!scenario.conflict){for(const result of results)expect(result).toEqual(scenario.expected);return;}
 const winners=new Set(results.map(result=>result.steps[0]!.label));
 expect([...winners].sort().join("|")).toBe(scenario.expected.steps[0]!.label);
 for(const result of results)expect(result.steps).toHaveLength(1);
});
