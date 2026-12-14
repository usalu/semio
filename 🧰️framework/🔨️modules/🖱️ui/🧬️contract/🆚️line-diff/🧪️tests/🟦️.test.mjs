import {test, expect} from 'bun:test';
import {readFileSync} from 'node:fs';
import Ajv from 'ajv';
import {diffArrays} from 'diff';
import {LINE_DIFF_LIMITS,lineDiffWork,driveLineDiff} from '../🟦️.ts';
const read=name=>JSON.parse(readFileSync(new URL(name,import.meta.url),'utf8'));
const cases=read('./🧫️fixtures/🔣️cases.json'), caseSchema=read('./🧫️fixtures/🔣️cases.schema.json'), limitSchema=read('../🧬️schema/🔣️.json');
function execute(a,b,limits=LINE_DIFF_LIMITS){let g=lineDiffWork(a,b,limits),step;do{step=g.next()}while(!step.done);return step.value}
test('schema-owned limits and neutral cases match independent diff costs',()=>{
 const ajv=new Ajv();expect(ajv.validate(limitSchema,LINE_DIFF_LIMITS)).toBe(true);expect(LINE_DIFF_LIMITS.synchronousCodeUnits).toBe(512);expect(LINE_DIFF_LIMITS.synchronousCells).toBe(4096);expect(ajv.validate(caseSchema,cases)).toBe(true);
 for(const row of cases.cases){const before=row.before.join('\n'),after=row.after.join('\n');const actual=execute(before,after,{...LINE_DIFF_LIMITS,...row.limits});expect(actual.kind).toBe(row.expected);if(actual.kind==='complete'){let l=before.split('\n'),r=after.split('\n');expect(actual.lines.filter(x=>x.kind!=='add').map(x=>x.text)).toEqual(l);expect(actual.lines.filter(x=>x.kind!=='remove').map(x=>x.text)).toEqual(r);expect(actual.lines.filter(x=>x.kind!=='equal').length).toBe(diffArrays(l,r).reduce((n,p)=>n+(p.added||p.removed?p.count:0),0));}}
});
test('large repeated equal prefix and invalid unicode',()=>{let prefix=Array.from({length:1600},(_,i)=>'common '+i%3).join('\n'),actual=execute(prefix+'\nold',prefix+'\nnew');expect(actual.kind).toBe('complete');if(actual.kind==='complete'){expect(actual.lines.length).toBe(1602);expect(actual.lines.at(-2).kind).toBe('remove');expect(actual.lines.at(-1).kind).toBe('add')}expect(execute('\ud800','').kind).toBe('invalid-text')});


function exact(before,after){const n=before.length,m=after.length,t=Array.from({length:n+1},()=>Array(m+1).fill(0));for(let i=n-1;i>=0;i--)for(let j=m-1;j>=0;j--)t[i][j]=before[i]===after[j]?1+t[i+1][j+1]:Math.max(t[i+1][j],t[i][j+1]);let out=[],i=0,j=0;while(i<n&&j<m){if(before[i]===after[j]){out.push({kind:'equal',text:before[i],beforeNo:i+1,afterNo:j+1});i++;j++}else if(t[i+1][j]>=t[i][j+1]){out.push({kind:'remove',text:before[i],beforeNo:i+1});i++}else{out.push({kind:'add',text:after[j],afterNo:j+1});j++}}while(i<n){out.push({kind:'remove',text:before[i],beforeNo:i+1});i++}while(j<m){out.push({kind:'add',text:after[j],afterNo:j+1});j++}return out}
test('all short repeated-line pairs preserve exact neutral ordering',()=>{
 const seq=[[]];for(let n=1;n<=5;n++)for(let mask=0;mask<2**n;mask++)seq.push(Array.from({length:n},(_,i)=>(mask>>i)&1?'a':'b'));
 for(const a of seq)for(const b of seq){const before=(a.length?a:['']).join('\n'),after=(b.length?b:['']).join('\n');const actual=execute(before,after);expect(actual.kind).toBe('complete');if(actual.kind==='complete')expect(actual.lines).toEqual(exact(before.split('\n'),after.split('\n')));const fallback=execute(before,after,{...LINE_DIFF_LIMITS,maxCells:0});expect(fallback.kind).toBe('complete');if(fallback.kind==='complete')expect(fallback.lines).toEqual(exact(before.split('\n'),after.split('\n')));}
});

test('large unrelated middle with safe prefix and suffix completes exactly',()=>{
 const left=Array.from({length:450},(_,i)=>'old-'+i),right=Array.from({length:450},(_,i)=>'new-'+i);const before=['head',...left,'tail','tail'],after=['head',...right,'tail','tail'];let g=lineDiffWork(before.join('\n'),after.join('\n')),step,progress=0;do{step=g.next();if(!step.done)progress++}while(!step.done);const result=step.value;expect(result.kind).toBe('complete');if(result.kind==='complete'){expect(result.lines).toEqual(exact(before,after));expect(result.lines.length).toBe(903);expect(result.lines.filter(x=>x.kind!=='equal').length).toBe(diffArrays(before,after).reduce((n,p)=>n+(p.added||p.removed?p.count:0),0));}
});
test('large overlapping middle refuses the bitset budget',()=>{
 const left=Array.from({length:450},(_,i)=>'old-'+i),right=Array.from({length:450},(_,i)=>'new-'+i);right[200]=left[250];expect(execute(left.join('\n'),right.join('\n'),{...LINE_DIFF_LIMITS,maxBitsetBytes:0}).kind).toBe('budget-exhausted');
});

test('under-cap disjoint inputs also complete in exact remove-first order',()=>{let left=Array.from({length:400},(_,i)=>'before-'+i),right=Array.from({length:400},(_,i)=>'after-'+i);const result=execute(left.join('\n'),right.join('\n'));expect(result.kind).toBe('complete');if(result.kind==='complete')expect(result.lines).toEqual(exact(left,right));});
test('large disjoint path yields, honors work limit and rejects unsafe suffix crossing',()=>{
 let left=Array.from({length:450},(_,i)=>'old-'+i+'x'.repeat(100)),right=Array.from({length:450},(_,i)=>'new-'+i+'y'.repeat(100));let g=lineDiffWork(left.join('\n'),right.join('\n')),step,progress=0;do{step=g.next();if(!step.done)progress++}while(!step.done);expect(progress).toBeGreaterThan(0);expect(step.value.kind).toBe('complete');expect(execute(left.join('\n'),right.join('\n'),{...LINE_DIFF_LIMITS,maxWork:100}).kind).toBe('budget-exhausted');
 left[0]='shared-tail';left.push('shared-tail');right.push('shared-tail');expect(execute(left.join('\n'),right.join('\n'),{...LINE_DIFF_LIMITS,maxBitsetBytes:0}).kind).toBe('budget-exhausted');
});
test('large tie cases match exact neutral order when budget permits',()=>{
 for(let k=0;k<16;k++){const left=Array.from({length:70},(_,i)=>'L'+((i+k)%7)),right=Array.from({length:70},(_,i)=>i===k?'L'+k:'R'+(i%7));const result=execute(left.join('\n'),right.join('\n'));expect(result.kind).toBe('complete');if(result.kind==='complete')expect(result.lines).toEqual(exact(left,right));}
});

test('cancelling a yielded disjoint probe prevents its next publication',()=>{
 let left=Array.from({length:450},(_,i)=>'before-'+i+'x'.repeat(100)),right=Array.from({length:450},(_,i)=>'after-'+i+'y'.repeat(100));let queued=new Set(),updates=[];const schedule=fn=>{queued.add(fn);return()=>queued.delete(fn)};const cancel=driveLineDiff(lineDiffWork(left.join('\n'),right.join('\n')),schedule,u=>updates.push(u));const run=queued.values().next().value;queued.delete(run);run();expect(updates.length).toBe(1);expect(updates[0].kind).toBe('pending');expect(updates[0].compared).toBeGreaterThan(0);expect(queued.size).toBe(1);cancel();expect(queued.size).toBe(0);expect(updates.length).toBe(1);
});


function generatedLines(caseData, size) {
  const pattern = (rows, pattern) => Array.from({ length: rows }, (_, index) => "v" + ((index + pattern.offset) * pattern.step) % caseData.modulus);
  return [pattern(size, caseData.before), pattern(size + caseData.afterExtraRows, caseData.after)];
}

test('word fallback preserves exact order for full overlapping 2048-line inputs',()=>{
 const [before,after]=generatedLines(cases.generated.overlap,cases.generated.overlap.sizes[0]);
 let step,g=lineDiffWork(before.join('\n'),after.join('\n')),progress=0;
 do { step=g.next(); if(!step.done) progress++; } while(!step.done);
 expect(step.value.kind).toBe('complete'); expect(progress).toBeGreaterThan(0);
 if(step.value.kind==='complete'){
  expect(step.value.lines).toEqual(exact(before,after));
  expect(step.value.lines.filter(row=>row.kind!=='equal').length).toBe(diffArrays(before,after).reduce((count,run)=>count+(run.added||run.removed?run.count:0),0));
 }
 expect(execute(before.join('\n'),after.join('\n'),{...LINE_DIFF_LIMITS,maxBitsetBytes:0}).kind).toBe('budget-exhausted');
 expect(execute(before.join('\n'),after.join('\n'),{...LINE_DIFF_LIMITS,maxWork:100}).kind).toBe('budget-exhausted');
});
test('word fallback preserves boundary carries and remove-first ties',()=>{
 for(const size of cases.generated.boundaries.sizes){
  const [before,after]=generatedLines(cases.generated.boundaries,size);
  const result=execute(before.join('\n'),after.join('\n'),{...LINE_DIFF_LIMITS,maxCells:0});
  expect(result.kind).toBe('complete');if(result.kind==='complete')expect(result.lines).toEqual(exact(before,after));
 }
});
test('cancelling an overlapping word fallback stops the scheduled continuation',()=>{
 const [before,after]=generatedLines(cases.generated.overlap,cases.generated.overlap.sizes[0]).map(lines=>lines.join('\n'));
 const queued=new Set(),updates=[],schedule=fn=>{queued.add(fn);return()=>queued.delete(fn)};
 const cancel=driveLineDiff(lineDiffWork(before,after),schedule,value=>updates.push(value));
 while(updates.length===0){const task=queued.values().next().value;queued.delete(task);task()}
 expect(updates.at(-1).kind).toBe('pending');expect(queued.size).toBe(1);cancel();expect(queued.size).toBe(0);expect(updates.length).toBe(1);
});
