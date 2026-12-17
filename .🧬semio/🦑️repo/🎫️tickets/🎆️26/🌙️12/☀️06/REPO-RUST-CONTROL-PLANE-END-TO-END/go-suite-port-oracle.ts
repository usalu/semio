import assert from "node:assert/strict";
import Ajv from "ajv";
import schema from "./go-suite-port.json" with {type:"json"};
import vectors from "./go-suite-port-vectors.json" with {type:"json"};
import {compileJsonSchemaSubset} from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const ajv=new Ajv({strict:false});
const contract=(kind:"Request"|"Reply")=>({...schema,$ref:"#/definitions/"+kind});
const checkers=(kind:"Request"|"Reply")=>{
  const reference=ajv.compile(contract(kind));
  const owned=compileJsonSchemaSubset(contract(kind));
  return (value:unknown)=>{
    const valid=reference(value);
    assert.equal(owned.validate(value).length===0,valid,"Repo schema validator diverges from Ajv");
    return valid;
  };
};
const requestShape=checkers("Request"),replyShape=checkers("Reply");
const binding=vectors.binding,request={version:1,operation:"go-suite",binding};
const defaults={original:true,claim:true,hold:true,cwd:true,physical:true,extent:true,registered:true,layout:true,scope:true,
  status:0,stdout:true,stderr:false,startAbort:false,endAbort:false,signal:null as string|null,current:true,
  timeout:false,reply:null as string|null,settled:true};
const same=(left:object,right:object)=>Object.entries(left).every(([key,value])=>Object.hasOwn(right,key)&&right[key as keyof typeof right]===value);
const inside=(path:string,root:string)=>path.startsWith(root+"/");
const coordinate=(path:string)=>path.split("/").every(part=>part!==""&&part!=="."&&part!==".."&&!part.endsWith(".")&&!part.endsWith(" ")&&!/[<>"|?*]/u.test(part));
const under=binding.module;
const owner=under.split("/").slice(0,-2).join("/");
const ownerTests=owner+"/🧪️tests";

function replyFor(kind:string|null){
  const answer={version:1,binding:{...binding},packages:[".","./pkg"],
    sourceReplacements:[[under+"/semio_source.go",under+"/🐹️.go"]],
    testReplacements:[[under+"/semio_test.go",ownerTests+"/case/🐹️.go"]]};
  switch(kind){
    case "oldNonce":answer.binding.request="f".repeat(32);break;
    case "oldSource":answer.binding.sourceDigest="f".repeat(64);break;
    case "oldLayout":answer.binding.layoutDigest="f".repeat(64);break;
    case "extra":Object.assign(answer,{command:"go"});break;
    case "escape":answer.sourceReplacements[0]![1]=under+"/../private.go";break;
    case "duplicate":answer.testReplacements[0]![0]=answer.sourceReplacements[0]![0]!;break;
    case "wrongKind":answer.sourceReplacements[0]![0]=under+"/wrong_test.go";break;
    case "outside":answer.sourceReplacements[0]![1]="neighbor/🐹️.go";break;
    case "caseAlias":answer.sourceReplacements.push([under+"/SEMIO_SOURCE.go",under+"/other.go"]);break;
  }
  return answer;
}

function outcome(override:Partial<typeof defaults>):string{
  const c={...defaults,...override};
  if(c.startAbort)return "cancelled";
  if(!(c.original&&c.claim&&c.hold&&c.cwd&&c.physical&&c.extent&&c.registered&&c.layout&&c.scope))return "managed";
  if(!c.settled)return "error";
  if(c.endAbort||c.status===130&&c.signal===null&&!c.stdout&&!c.stderr)return "cancelled";
  if(!c.current||c.timeout)return "error";
  if(c.status===75&&c.signal===null&&!c.stdout&&!c.stderr)return "managed";
  if(c.status!==0||c.signal!==null||!c.stdout||c.stderr)return "error";
  const answer=replyFor(c.reply);
  if(!replyShape(answer)||!same(binding,answer.binding))return "error";
  for(const name of answer.packages)if(name!=="."&&!coordinate(name.slice(2)))return "error";
  if(!answer.packages.includes(c.reply==="badPackage"?"./unplanned":"."))return "error";
  const targets=new Set<string>();
  for(const [test,rows] of [[false,answer.sourceReplacements],[true,answer.testReplacements]] as const){
    for(const [target,source] of rows){
      const identity=target!.normalize("NFC").toLowerCase();
      if(target!.length>256||source!.length>256||!coordinate(target!)||!coordinate(source!)||!inside(target!,under)
        ||!(inside(source!,under)||test&&inside(source!,ownerTests))||!target!.endsWith(".go")
        ||target!.endsWith("_test.go")!==test||!source!.endsWith(".go")||targets.has(identity))return "error";
      targets.add(identity);
    }
  }
  return "native";
}

assert.equal(requestShape(request),true);
assert.equal(requestShape({...request,binding:{...binding,module:"neighbor"}}),false);
assert.equal(requestShape({...request,binding:{...binding,sourceDigest:"short"}}),false);
for(const [name,extra] of vectors.malformed)assert.equal(requestShape({...request,...extra}),false,String(name));
for(const [name,override,expected] of vectors.cases)assert.equal(outcome(override as Partial<typeof defaults>),expected,String(name));
console.log(JSON.stringify({version:vectors.version,outcomes:vectors.cases.length,malformed:vectors.malformed.length+2,validators:["Repo","Ajv"]}));
