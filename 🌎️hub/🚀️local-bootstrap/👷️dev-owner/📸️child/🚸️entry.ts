import {join} from "node:path";
import {admitRetainedProcessMatrixFrameV1} from "./🟦️.ts";
import {withRetainedHubChildCustodyV1} from "./🪪️custody/🟦️.ts";

await withRetainedHubChildCustodyV1(async(frame,invocation,custody)=>{
 const matrix=frame.matrix?admitRetainedProcessMatrixFrameV1(frame,invocation):undefined;
 const {DevLocalHubScript}=await import(join(frame.overlay,"🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts"));
 const owner=new DevLocalHubScript(join(frame.workspace,"🌎️hub/📦️packages/🦀️rust"),frame.workspace,invocation);
 if(!matrix)return owner.run(frame.args);
 if(!custody)throw Error("Actual retained matrix child custody required");
 const {runRetainedProcessAcceptanceV1}=await import(join(frame.overlay,"✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/stage.ts"));
 const result=await runRetainedProcessAcceptanceV1(owner,invocation,matrix,custody);
 process.stdout.write(JSON.stringify({version:1,kind:"retained-process-matrix",...result})+"\n");
});
