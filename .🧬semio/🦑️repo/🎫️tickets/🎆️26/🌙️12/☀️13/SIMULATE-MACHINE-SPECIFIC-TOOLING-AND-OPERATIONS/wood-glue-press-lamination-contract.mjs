const f=await Bun.file(new URL('./wood-glue-press-lamination.json',import.meta.url)).json();
export const variant='gluePressLamination',tool=Object.keys(f.machine),arrays={lowerPlatenMin:3,lowerPlatenMax:3},signed=new Set(Object.keys(arrays)),booleans=new Set(['woodGlueConfirmed','spreadConfirmed']),texts=new Set(['lowerInput']),authored=['lowerInput',...Object.keys(arrays),...booleans],fields=[...tool,...authored];
export const snake=s=>s.replace(/[A-Z]/g,c=>'_'+c.toLowerCase()),paramUnit=k=>['openTime','clampTime'].includes(k)?'Duration':'Length';
export const measure={measure:variant,...f.machine,lowerInput:f.panels[0].id,lowerPlatenMin:f.lowerPlaten[0],lowerPlatenMax:f.lowerPlaten[1],woodGlueConfirmed:true,spreadConfirmed:true};
export const recipe={recipe:variant,...Object.fromEntries(tool.map(k=>[k,k]))};
