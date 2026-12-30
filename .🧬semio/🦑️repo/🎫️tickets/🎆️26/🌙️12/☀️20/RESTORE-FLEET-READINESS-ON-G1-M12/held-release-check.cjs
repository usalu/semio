const fs=require('fs');
const path=require('path');
const Ajv=require('ajv');
const schema=JSON.parse(fs.readFileSync(path.join(__dirname,'held-release.schema.json'),'utf8'));
const fixture=JSON.parse(fs.readFileSync(path.join(__dirname,'held-release.cases.json'),'utf8'));
const valid=new Ajv({allErrors:true}).compile(schema);
if(!valid(fixture))throw Error(JSON.stringify(valid.errors));
const fields=['latch','pointerDurable','receiptDurable','receiptValidated','epochMatches','witnessMatches','cutCurrent','ownOriginCovered','quorumComplete','preservedMarker'];
for(const row of fixture.cases){const got=fields.every(key=>row[key]===true)?'eligible':'hold';if(got!==row.expected)throw Error(row.name);}
if(fields.every(key=>({})[key]===true))throw Error('missing evidence');
for(const t of fixture.traces){const s=Object.fromEntries(fields.map(k=>[k,true]));s.pointerDurable=false;s.receiptDurable=false;s.receiptValidated=false;for(const step of t.steps){if(step==='pointer')s.pointerDurable=true;else if(step==='receipt')s.receiptDurable=s.pointerDurable;else if(step==='verify')s.receiptValidated=s.receiptDurable;else if(step==='crash')s.receiptValidated=false;else if(step==='winner-advanced')s.cutCurrent=false;else if(step==='stale-epoch')s.epochMatches=false;else if(step==='own-missing')s.ownOriginCovered=false;else if(step==='quorum-lost')s.quorumComplete=false;else throw Error('transition');}if((fields.every(k=>s[k]===true)?'eligible':'hold')!==t.expected)throw Error(t.name);}
console.log(`AJV and independent Node checked ${fixture.cases.length} release cases and ${fixture.traces.length} traces`);
