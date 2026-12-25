import {mkdtempSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

/** 🧪️ Asks every ready worker for the same cheap named operation through the live client and through a staged one, and counts how the asks end. `bun <this> <mirror-root> <result.json> [<rounds>]`, from the repository root; the mirror holds the staged client under the same repository paths. */
const [mirror,result,rounds="1"]=process.argv.slice(2);
if(!mirror||!result)throw new Error("usage: <mirror-root> <result.json> [<rounds>]");
const root=process.cwd(),offload="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload";
const clients={before:await import(join(root,offload,"🛰️remote-operation/🔌️client/🟦️.ts")),after:await import(join(mirror,offload,"🛰️remote-operation/🔌️client/🟦️.ts"))};
const {remoteRunArgumentsV1}=await import(join(root,offload,"🛰️remote-operation/⌨️command/🟦️.ts")),{fleetCheckoutReplicaV1}=await import(join(root,offload,"🔬️checkout-test/🧭️replica/🟦️.ts"));
const rows:Record<string,unknown>[]=[];
for(let round=0;round<Number(rounds);round++){
 const workers=[...await fleetCheckoutReplicaV1(root)!.peers!("darwin-arm64",AbortSignal.timeout(60_000))];
 await Promise.all(workers.flatMap(worker=>Object.entries(clients).map(async([client,module])=>{
  const started=Date.now(),parsed=remoteRunArgumentsV1(["run","--on="+worker,"--seconds=300","leases","status"]);
  const outcome=await module.runRemoteOperationV1({root,memoRoot:mkdtempSync(join(tmpdir(),"semio-queue-probe-")),environment:{...process.env},id:parsed.id,arguments:parsed.arguments,target:parsed.target,budget:parsed.budget??{seconds:300,memoryMegabytes:512},language:"en",signal:AbortSignal.timeout(420_000),ports:{replica:fleetCheckoutReplicaV1(root)!}});
  const row={round,client,worker,seconds:Math.round((Date.now()-started)/1000),kind:outcome.kind,code:outcome.fault?.code??"",detail:String(outcome.fault?.en??"").slice(-160)};
  rows.push(row);console.log(JSON.stringify(row));writeFileSync(result,JSON.stringify(rows,null,1));
 })));
}
process.exit(0);
