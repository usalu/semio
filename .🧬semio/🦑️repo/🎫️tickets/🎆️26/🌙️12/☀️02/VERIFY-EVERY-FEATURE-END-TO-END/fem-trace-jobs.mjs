import {readFileSync} from 'node:fs';
const t=JSON.parse(readFileSync(process.argv[2],'utf8')).calls[0];const group={};
for(const c of t.calls.filter(c=>c.interface==='jobs'&&['startJob','stepJob','readJobOutput','acknowledgeJobOutput'].includes(c.function))){const id=c.args[0]?.$int??JSON.stringify(c.args[0]);const row=group[id]??={id,counts:{},first:c.seq,last:c.seq,steps:{},start:null};row.last=c.seq;row.counts[c.function]=(row.counts[c.function]??0)+1;if(c.function==='startJob')row.start=c.outcome;if(c.function==='stepJob'){const o=c.outcome?.ok;const state=o?.outcome?.state??(o?.refusal?.$none?'running':JSON.stringify(o?.refusal));row.steps[state]=(row.steps[state]??0)+1;row.lastWork=o?.workUnitsSpent?.$int;}}
for(const row of Object.values(group))console.log(JSON.stringify(row));
