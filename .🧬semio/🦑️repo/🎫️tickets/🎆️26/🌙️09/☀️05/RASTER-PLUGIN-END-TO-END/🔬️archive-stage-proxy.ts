import { appendFileSync, mkdirSync } from "node:fs";
import { join } from "node:path";
const dir = join(import.meta.dir, "🗑️generated"); mkdirSync(dir, { recursive: true });
const events: unknown[] = []; let written = 0;
const proxyPort=Number(process.env.RASTER_ARCHIVE_TRACE_PORT ?? 6072), upstreamPort=Number(process.env.RASTER_ARCHIVE_UPSTREAM_PORT ?? 6060);
if(!Number.isSafeInteger(proxyPort)||proxyPort<1||proxyPort>65535||!Number.isSafeInteger(upstreamPort)||upstreamPort<1||upstreamPort>65535)throw Error("Explicit valid archive proxy ports required");
const log = `const archiveStageTrace=(event,data={})=>{void fetch("/__archive_trace",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify({event,...data},(_,v)=>typeof v==="bigint"?v.toString():v)}).catch(()=>{});};\n`;
Bun.serve({hostname:"127.0.0.1",port:proxyPort,async fetch(request){
 const url=new URL(request.url);
 if(url.pathname==="/__archive_trace") {if(request.method==="POST"){const v=await request.json();events.push(v);if(events.length>512)events.shift();if(written++ < 4096) appendFileSync(join(dir,`archive-stage-metadata-${proxyPort}.jsonl`),JSON.stringify(v)+"\n");return new Response(null,{status:204});}return Response.json(events);}
 const target=new URL(url.pathname+url.search,`http://127.0.0.1:${upstreamPort}`),headers=new Headers(request.headers);headers.delete("if-none-match");headers.delete("if-modified-since");
 const response=await fetch(target,{method:request.method,headers,redirect:"manual",...(["GET","HEAD"].includes(request.method)?{}:{body:request.body,duplex:"half"} as any)});const out=new Headers(response.headers);out.delete("content-encoding");out.delete("content-length");
 const path=decodeURIComponent(url.pathname);let pairs: [string,string][]=[];
 if(path.endsWith("/🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx")) pairs=[
 ['await load(archiveInstanceId, archive, task.signal, (status) => task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId, operation: status.operation, state: status.state }));','archiveStageTrace("load-begin",{instanceId:archiveInstanceId}); await load(archiveInstanceId, archive, task.signal, (status) => { archiveStageTrace("load-status",{instanceId:archiveInstanceId,operation:status.operation,state:status.state,completed:status.completed,total:status.total}); task.progress(status.completed, status.total > 0 ? status.total : null, { instanceId: archiveInstanceId, operation: status.operation, state: status.state }); }); archiveStageTrace("load-return",{instanceId:archiveInstanceId});'],
 ['notifyDocumentTransfer("imported", picked.name, "info");','archiveStageTrace("import-terminal",{result:"success"}); notifyDocumentTransfer("imported", picked.name, "info");'],
 ['const notice = task.signal.aborted ? "import-cancelled" : "import-failed";','const notice = task.signal.aborted ? "import-cancelled" : "import-failed"; archiveStageTrace("import-terminal",{result:notice,errorType:error?.name ?? typeof error});'],
 ['const before = await owner.handle.readAppDocumentIdentity(instanceId);','archiveStageTrace("archive-identity-before-start",{instanceId}); const before = await owner.handle.readAppDocumentIdentity(instanceId); archiveStageTrace("archive-identity-before-end",{instanceId});'],
 ['const archive = await owner.handle.readAppDocumentArchive(instanceId);','archiveStageTrace("old-archive-start",{instanceId}); const archive = await owner.handle.readAppDocumentArchive(instanceId); archiveStageTrace("old-archive-end",{instanceId});'],
 ['const after = await owner.handle.readAppDocumentIdentity(instanceId);','archiveStageTrace("archive-identity-after-start",{instanceId}); const after = await owner.handle.readAppDocumentIdentity(instanceId); archiveStageTrace("archive-identity-after-end",{instanceId});']
 ];
 if(path.endsWith("/🏛️ShellHost/🗂️local-catalog/📥️artifact/💾️opening/🟦️.ts")) pairs=[
 ['port.progress(completed, 5);','archiveStageTrace("keep-progress",{completed,total:5}); port.progress(completed, 5);'],
 ['const identity = await port.identity();','archiveStageTrace("keep-identity-start"); const identity = await port.identity(); archiveStageTrace("keep-identity-end");'],
 ['const archive = await port.archive();','archiveStageTrace("keep-archive-start"); const archive = await port.archive(); archiveStageTrace("keep-archive-end");'],
 ['port.progress(5, 5);','archiveStageTrace("keep-terminal",{result:"success"}); port.progress(5, 5);'],
 ['if (!await port.write(admission)) throw new Error("natural-file.archive-not-persisted");','archiveStageTrace("keep-write-start"); const writeAccepted = await port.write(admission); archiveStageTrace("keep-write-end",{accepted:writeAccepted === true}); if (!writeAccepted) throw new Error("natural-file.archive-not-persisted");'],
 ['} catch (error) {','} catch (error) { const known = ["natural-file.no-data-folder","natural-file.invalid-request","natural-file.document-already-kept","natural-file.archive-not-persisted","natural-file.open-owner-retired","natural-file.attachment-refused","natural-file.catalog-not-persisted","natural-file.panel-unavailable"]; archiveStageTrace("keep-terminal",{result:"error",errorType:error?.name ?? typeof error,category:known.includes(error?.message) ? error.message : "other"});']
 ];
 if(!pairs.length)return new Response(response.body,{status:response.status,headers:out});
 let body=await response.text();for(const [a,b] of pairs){if(!body.includes(a))return new Response("archive diagnostic anchor missing",{status:502});body=body.replace(a,b);}return new Response(log+body,{status:response.status,headers:out});
}});
console.log(`Archive diagnostic: http://127.0.0.1:${proxyPort}/?plugin=raster ; /__archive_trace`);
