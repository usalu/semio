export function wholeRunHits(ops, query) {
 const groups=[];let group=[], inText=false;
 const close=()=>{if(group.length)groups.push(group);group=[]};
 for(const op of ops){
  if(op.kind==='BT'){close();inText=true;continue;}
  if(op.kind==='ET' || op.kind==='page'){close();inText=false;continue;}
  if(inText && op.kind==='Tj' && op.visible===true && op.displayed===true && typeof op.text==='string' && op.text.length>0 && typeof op.id==='string' && Array.isArray(op.rect) && op.rect.length===4 && op.rect.every(Number.isFinite) && op.rect[2]>0 && op.rect[3]>0)group.push(op);else close();
 }close();
 if(!query)return [];
 const out=[];for(const runs of groups)for(let first=0;first<runs.length;first++) {let text='';for(let last=first;last<runs.length;last++){text+=runs[last].text;if([...text].length>[...query].length)break;if(last>first&&text===query)out.push(runs.slice(first,last+1).map(run=>({id:run.id,start:0,end:[...run.text].length,rect:run.rect})));}}
 return out;
}
