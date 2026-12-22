import schema from "../../🧬️cancel-diagnostic.json" with {type:"json"};

type Reason="source-drift"|"control-abort"|"deadline"|"capture-failure";
/** 🧾️ Publishes only the actual bounded cancellation cause without delaying termination. */
export function publishCargoArtifactCancellationV1(write:(line:string)=>void,reason:Reason):void{
 try{write(schema.framePrefix+JSON.stringify({event:schema.event,reason})+"\n");}catch{}
}
