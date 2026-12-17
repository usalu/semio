import {registerHooks} from "node:module";
import {join,isAbsolute} from "node:path";
import {pathToFileURL} from "node:url";

export function summarizeGuestTrace(trace) {
 const calls=trace.calls.filter(call=>call.function!=="operationClockUs").slice(-16).map(call=>{
  const encoded=JSON.stringify(call.outcome);
  return {seq:call.seq,side:call.side,interface:call.interface,function:call.function,outcome:encoded.length<=2000?call.outcome:{truncated:true,head:encoded.slice(0,2000)}};
 });
 return {schema:trace.schema,actorId:trace.actorId,wasmSha256:trace.wasmSha256,truncated:trace.truncated,totalCalls:trace.calls.length,calls};
}

export function instrumentGuestWorker(source) {
 const replacements = [
  ["}, loadCore);", "}, loadCore, null, true);"],
  ["const raw: unknown = await api.poll(event ? [event] : [], phase === \"read\" && !commandAdmitted ? page : undefined, undefined, budget);", "let raw: unknown; try { raw = await api.poll(event ? [event] : [], phase === \"read\" && !commandAdmitted ? page : undefined, undefined, budget); } catch (error) { try { console.error(JSON.stringify({kind: \"bim-guest-poll-failure\",appId,phase,turn,error:String(error),trace:globalThis.__bimGuestTraceSummary(api.guestTrace())},(_,value)=>typeof value===\"bigint\"?value.toString():value)); } catch {} throw error; }"]
 ];
 for (const [before,after] of replacements) {
  if (source.split(before).length !== 2) throw Error("Unexpected retained worker source");
  source=source.replace(before,after);
 }
 return source;
}

if (process.argv[2] && isAbsolute(process.argv[2])) {
 globalThis.__bimGuestTraceSummary=summarizeGuestTrace;
 const target=pathToFileURL(join(process.argv[2],"🌎️hub/🧩️compositions/🏙️bim/🧪️tests/🌐️guest/👷️worker/🟦️.ts")).href;
 registerHooks({load(url,context,nextLoad) {
  const result=nextLoad(url,context);
  if (url!==target) return result;
  const source=instrumentGuestWorker(String(result.source));
  console.error(JSON.stringify({kind:"bim-guest-trace-loaded",target:url}));
  return {...result,source};
 }});
}
