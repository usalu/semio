import {readFile,writeFile} from 'node:fs/promises';
const base='/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status', file=base+'/🧬️schema/🔣️.json';
const changes={
'Scheduler: {running} running, {queued} queued, {reserved} of {budget} MB reserved, {shared} shared request(s){longest}':'Scheduler dispatch: {running} dispatched, {queued} in scheduler queue, {reserved} of {budget} MB dispatch budget reserved, {shared} shared request(s){longest}',
'Planer: {running} laufen, {queued} warten, {reserved} von {budget} MB reserviert, {shared} geteilte Anfrage(n){longest}':'Planerzuweisung: {running} zugewiesen, {queued} in Planerwarteschlange, {reserved} von {budget} MB Planerbudget reserviert, {shared} geteilte Anfrage(n){longest}',
', longest wait {waited}':', longest scheduler queue wait {waited}',
', längste Wartezeit {waited}':', längste Planerwartezeit {waited}',
'  run {key} [{agents}] {reserve} MB, {run}{progress}{stopping}':'  dispatched {key} [{agents}] {reserve} MB dispatch budget, {run} since dispatch{progress}{stopping}',
'  läuft {key} [{agents}] {reserve} MB, {run}{progress}{stopping}':'  zugewiesen {key} [{agents}] {reserve} MB Planerbudget, seit {run} zugewiesen{progress}{stopping}',
'  #{position} {key} [{agents}] {reserve} MB, {priority}, depth {depth}, waiting {waited}':'  scheduler queue #{position} {key} [{agents}] {reserve} MB dispatch budget, {priority}, depth {depth}, waiting {waited}',
'  #{position} {key} [{agents}] {reserve} MB, {priority}, Tiefe {depth}, wartet {waited}':'  Planerwarteschlange #{position} {key} [{agents}] {reserve} MB Planerbudget, {priority}, Tiefe {depth}, wartet {waited}',
'  agent {agent}: {running} running, {queued} queued, {served} served ({percent}%)':'  agent {agent}: {running} dispatched, {queued} in scheduler queue, {served} served ({percent}%)',
'  Agent {agent}: {running} laufen, {queued} warten, {served} bedient ({percent}%)':'  Agent {agent}: {running} zugewiesen, {queued} in Planerwarteschlange, {served} bedient ({percent}%)'};
const runtime=base+'/🧬️schema/🗜️runtime/🔣️.json',old=await readFile(file,'utf8'), oldRuntime=await readFile(runtime,'utf8');let next=old, nextRuntime=oldRuntime;
for(const [before,after] of Object.entries(changes)){if(old.split(before).length!==2)throw Error('Missing or ambiguous source text: '+before);if([...before.matchAll(/\{[A-Za-z]+\}/g)].map(x=>x[0]).sort().join()!==[...after.matchAll(/\{[A-Za-z]+\}/g)].map(x=>x[0]).sort().join())throw Error('Placeholder mismatch');next=next.replace(before,after);if(oldRuntime.split(before).length!==2)throw Error('Missing Rust runtime text: '+before);nextRuntime=nextRuntime.replace(before,after)}
const a=JSON.parse(old),b=JSON.parse(next);if(JSON.stringify(Object.keys(a.definitions.Messages.const))!==JSON.stringify(Object.keys(b.definitions.Messages.const)))throw Error('Message keys changed');
const ts=await readFile(base+'/🟦️.ts','utf8'),rust=await readFile(base+'/⌨️command/🗓️scheduler/🦀️.rs','utf8');for(const key of ['scheduler.run','scheduler.queued','scheduler.agent','scheduler.longest'])if(!ts.includes(key)||!rust.includes(key))throw Error('Formatter missing '+key);
if(JSON.stringify(JSON.parse(next).definitions.Messages.const)!==JSON.stringify(JSON.parse(nextRuntime).schema.definitions.Messages.const))throw Error('Runtime messages diverge');
export async function apply(){if(await readFile(file,'utf8')!==old||await readFile(runtime,'utf8')!==oldRuntime)throw Error('Source changed');await writeFile(file,next);await writeFile(runtime,nextRuntime)}
console.log('Verified ten bilingual substitutions, unchanged placeholders and keys, both formatter consumers and Rust runtime subset; no live edits');
