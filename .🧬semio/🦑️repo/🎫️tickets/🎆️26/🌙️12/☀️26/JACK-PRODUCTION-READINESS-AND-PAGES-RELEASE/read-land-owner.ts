import{readFile}from'node:fs/promises';
const base='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';
for(const file of ['🚉️land/🔬️gates/🟦️.ts','🚉️land/🛰️remote/🟦️.ts','🔬️typecheck/🏃️local/🟦️.ts','🔬️typecheck/🟦️.ts']){let l=(await readFile(base+file,'utf8')).split('\n');console.log('\nFILE',file);for(let i=0;i<l.length;i++)if(/landTypecheckV1|typecheckHeapMegabytesV1|sizeGateRequestV1|cache|receipt|typescript.*memory|memoryMegabytes|compiler.heap|scripts=|wanted\(|viaFleet|SEMIO_LAND_REMOTE/i.test(l[i]))console.log(`${i+1}: ${l[i].slice(0,600)}`)}
for(const file of ['🔬️typecheck/🛂️capacity/🟦️.ts','🔬️typecheck/🧠️heap/🟦️.ts'])console.log('\nFILE',file,await readFile(base+file,'utf8'));
for(const [file,a,b] of [['🚉️land/🔬️gates/🟦️.ts',100,112],['🚉️land/🔬️gates/🟦️.ts',155,172],['🚉️land/🔬️gates/🟦️.ts',395,430],['🔬️typecheck/🟦️.ts',300,315]] as const){const l=(await readFile(base+file,'utf8')).split('\n');console.log(file,l.slice(a-1,b).map((x,i)=>`${a+i}: ${x}`).join('\n'));}
const policy=JSON.parse(await readFile(base+'🔬️typecheck/🔣️.json','utf8'));console.log('compiler policy',JSON.stringify(policy.compiler));
