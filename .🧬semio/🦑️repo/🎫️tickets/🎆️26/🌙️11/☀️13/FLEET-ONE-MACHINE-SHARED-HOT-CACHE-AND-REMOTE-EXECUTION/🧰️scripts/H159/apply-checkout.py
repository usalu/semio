import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/"
C=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
S="stage-1"
# policy ts
edit(S,C+"📐️policy/🟦️.ts",'budgetSeconds:number;stretchBasisPoints?:number;environment?:Readonly<Record<string,string>>}>;','budgetSeconds:number;stretchBasisPoints?:number;needs?:Readonly<{managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>;environment?:Readonly<Record<string,string>>}>;')
edit(S,C+"📐️policy/🟦️.ts",'type Definition="Policy"|"Request"|"Result"|"Fault"|"Cut"|"Chunk"|"Measures";','''/** 🚫️ What a worker returns instead of a result when it lacks something the file declared it needs (a managed tool it could not provision, a system tool, a condition of the machine): the origin and cut like a result, the needs it could not meet and the message in both languages. The requester then asks the next machine and never mistakes this for a verdict.
 * @see ../🧬️schema/🔣️.json */
export type CheckoutTestUnmetV1=Readonly<{version:1;origin:string;cut:CheckoutTestCutV1;unmet:readonly Readonly<{kind:"managed"|"system"|"condition";id:string}>[];message:Readonly<{en:string;de:string}>}>;

type Definition="Policy"|"Request"|"Result"|"Fault"|"Unmet"|"Cut"|"Chunk"|"Measures";''')
# schema
edit(S,C+"🧬️schema/🔣️.json",'''        "stretchBasisPoints": {"type": "integer", "minimum": 10000, "maximum": 640000},''','''        "stretchBasisPoints": {"type": "integer", "minimum": 10000, "maximum": 640000},
        "needs": {
          "type": "object",
          "additionalProperties": false,
          "properties": {
            "managed": {"type": "array", "maxItems": 16, "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]{0,40}$"}},
            "system": {"type": "array", "maxItems": 16, "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]{0,40}$"}},
            "conditions": {"type": "array", "maxItems": 16, "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]{0,40}$"}}
          }
        },''')
edit(S,C+"🧬️schema/🔣️.json",'''    "Fault": {''','''    "Unmet": {
      "type": "object",
      "additionalProperties": false,
      "required": ["version", "origin", "cut", "unmet", "message"],
      "properties": {
        "version": {"const": 1},
        "origin": {"type": "string", "minLength": 1},
        "cut": {"$ref": "#/definitions/Cut"},
        "unmet": {"type": "array", "minItems": 1, "maxItems": 48, "items": {"type": "object", "additionalProperties": false, "required": ["kind", "id"], "properties": {"kind": {"enum": ["managed", "system", "condition"]}, "id": {"type": "string", "minLength": 1, "maxLength": 80}}}},
        "message": {"type": "object", "additionalProperties": false, "required": ["en", "de"], "properties": {"en": {"type": "string", "maxLength": 2000}, "de": {"type": "string", "maxLength": 2000}}}
      }
    },
    "Fault": {''')
edit(S,C+"🧬️schema/🔣️.json",'''      "detail.fault": "the test run failed on''','''      "detail.unmet": "no machine of the fleet that was asked has what the file declares it needs ({needs}); last asked: {origin}",
      "unmet.message": "this machine lacks what the test file declares it needs: {needs}",
      "detail.fault": "the test run failed on''')
edit(S,C+"🧬️schema/🔣️.json",'''      "detail.fault": "der Testlauf scheiterte auf''','''      "detail.unmet": "keine der befragten Maschinen der Flotte hat, was die Datei als Bedarf deklariert ({needs}); zuletzt gefragt: {origin}",
      "unmet.message": "dieser Rechner hat nicht, was die Testdatei als Bedarf deklariert: {needs}",
      "detail.fault": "der Testlauf scheiterte auf''')
# worker
W=C+"👷️worker/🟦️.ts"
edit(S,W,'''import {awaitCheckoutRevisionV1,''','''import {ensureTestFileNeedsV1,machineTestFileNeedsPortsV1,type TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";
import {testFileUnmetTextV1} from "../../../../🔬️test-file/🟦️.ts";
import {awaitCheckoutRevisionV1,''')
edit(S,W,'cwd:string;nonce:string;origin:string;finish(streams:Streams):Promise<Streams>}>','cwd:string;nonce:string;origin:string;answer?:Streams;finish(streams:Streams):Promise<Streams>}>')
edit(S,W,'argv?:(repo:string,file:string)=>readonly string[];waitMilliseconds?:number;','argv?:(repo:string,file:string)=>readonly string[];needs?:(need:Readonly<{file:string;managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>,signal:AbortSignal)=>Promise<TestFileNeedsOutcomeV1>;waitMilliseconds?:number;')
edit(S,W,'''   const cut=(await input.replica.cut())??request.cut,''','''   if(request.needs!==undefined){
    const outcome=await (input.needs??((need,abort)=>ensureTestFileNeedsV1(need,machineTestFileNeedsPortsV1({root:input.root,repo:input.repo,environment:input.environment}),abort)))({file:request.file,...request.needs},signal);
    if(!outcome.met){
     const at=(await input.replica.cut())??request.cut,text=(language:"en"|"de")=>checkoutTestTextV1(language,"unmet.message",{needs:testFileUnmetTextV1(language,outcome.unmet)}),answer={version:1,origin:input.replica.origin,cut:at,unmet:outcome.unmet,message:{en:text("en"),de:text("de")}};
     return{kind:"run",argv:[],cwd:input.root,env:{},nonce:request.nonce,origin:input.replica.origin,answer:{exitCode:0,stderr:new Uint8Array(0),stdout:new TextEncoder().encode(JSON.stringify(answer))},async finish(streams){return streams;}};
    }
   }
   const cut=(await input.replica.cut())??request.cut,''')
# worker main
edit(S,B+"🌐️remote-execution/👷️worker/🟦️.ts",'const collected:Collected=checkoutRun!==undefined?await execute(','const collected:Collected=checkoutRun?.answer!==undefined?{...checkoutRun.answer,timedOut:false,cancelled:false}:checkoutRun!==undefined?await execute(')
# client
K=C+"🔌️client/🟦️.ts"
edit(S,K,'type CheckoutTestFaultV1,type CheckoutTestRequestV1,type CheckoutTestResultV1}','type CheckoutTestFaultV1,type CheckoutTestRequestV1,type CheckoutTestResultV1,type CheckoutTestUnmetV1}')
edit(S,K,'''|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;fault?:CheckoutTestFaultV1}>;''','''|Readonly<{kind:"local";reason:OffloadReasonV1;detail:string;fault?:CheckoutTestFaultV1}>|Readonly<{kind:"unmet";origin:string;unmet:CheckoutTestUnmetV1["unmet"];detail:string}>;''')
edit(S,K,'stretchBasisPoints?:number;language:"en"|"de";retryMilliseconds?:number;','stretchBasisPoints?:number;needs?:CheckoutTestRequestV1["needs"];language:"en"|"de";retryMilliseconds?:number;')
edit(S,K,'...input.stretchBasisPoints===undefined?{}:{stretchBasisPoints:input.stretchBasisPoints},','...input.stretchBasisPoints===undefined?{}:{stretchBasisPoints:input.stretchBasisPoints},...input.needs===undefined?{}:{needs:input.needs},')
edit(S,K,'''    const faulted=checkoutTestFaultOfV1(outputs.stdout);''','''    const lacking=checkoutTestUnmetOfV1(outputs.stdout);
    if(lacking!==undefined)return{kind:"unmet",origin:lacking.origin,unmet:lacking.unmet,detail:checkoutTestBothV1("detail.unmet",{needs:lacking.unmet.map(row=>row.kind+" "+row.id).join(", "),origin:lacking.origin})};
    const faulted=checkoutTestFaultOfV1(outputs.stdout);''')
edit(S,K,'''/** 🚨️ The typed fault a worker returned''','''/** 🚫️ The typed answer of a worker that lacks what the file declares it needs, when its answer is one; `undefined` for any other answer. */
export function checkoutTestUnmetOfV1(bytes:Uint8Array):CheckoutTestUnmetV1|undefined{
 let value:unknown;
 try{value=JSON.parse(new TextDecoder().decode(bytes));}catch{return undefined;}
 return typeof value==="object"&&value!==null&&"unmet" in value&&checkoutTestProblemV1("Unmet",value)===undefined?value as CheckoutTestUnmetV1:undefined;
}

/** 🚨️ The typed fault a worker returned''')
edit(S,K,'''  let last:CheckoutTestOutcomeV1=local("no-idle-machine"),candidates=peers;''','''  let last:CheckoutTestOutcomeV1=local("no-idle-machine"),candidates=peers,lacking:CheckoutTestOutcomeV1|undefined;''')
edit(S,K,'''    try{last=await attempt(pin);}finally{if(pin!==undefined)input.claim?.delete(pin);}
    if(last.kind==="done"||!NEXT_MACHINE_V1.has(last.reason))return last;
   }''','''    try{last=await attempt(pin);}finally{if(pin!==undefined)input.claim?.delete(pin);}
    if(last.kind==="unmet"){lacking=last;continue;}
    if(last.kind==="done"||!NEXT_MACHINE_V1.has(last.reason))return last;
    if(last.reason==="no-idle-machine")busy=true;
   }
   if(lacking!==undefined&&!busy)return lacking;
   if(last.kind==="unmet")last=local("no-idle-machine");''')
edit(S,K,'''  for(;;){
   const free=candidates===undefined''','''  for(let busy=false;;busy=false){
   const free=candidates===undefined''')
