const barriers = new Set(['ET','BT','Tm','T*','Td','quote','double']);
const shows = new Set(['Tj','TJ']);
function following(ops, at) { for(const op of ops.slice(at+1)){if(barriers.has(op.k))return 'barrier';if(shows.has(op.k))return 'show';}return 'end'; }
function patch(op, edit, next) {
 if(edit.failFont || !['Tj','TJ','quote','double'].includes(op.k))return null;
 const restore=[];
 if(next==='show'){
  if(edit.singular || (edit.advance!==0 && edit.size*edit.scale===0))return null;
  restore.push({k:'Tm',line:edit.line});
  if(edit.advance!==0)restore.push({k:'TJ',amount:-edit.advance*100000/(edit.size*edit.scale)});
 }
 let paint=op.k==='TJ'&&edit.directional?{k:'Tj',text:edit.text}:{...op,text:edit.text};
 if(edit.font===edit.oldFont)return [paint,...restore];
 const replacement=[];
 if(paint.k==='quote'){replacement.push({k:'T*'});paint={k:'Tj',text:edit.text};}
 else if(paint.k==='double'){replacement.push({k:'Tw',value:paint.word},{k:'Tc',value:paint.char},{k:'T*'});paint={k:'Tj',text:edit.text};}
 replacement.push({k:'Tf',name:edit.font,size:edit.size},paint);
 if(edit.oldFont)replacement.push({k:'Tf',name:edit.oldFont,size:edit.size});
 return [...replacement,...restore];
}
export function reverseSplice(ops, edits) {
 const out=structuredClone(ops), resources=[];let refused=0;
 for(const edit of [...edits].sort((a,b)=>b.at-a.at)){
  const replacement=patch(out[edit.at],edit,following(out,edit.at));
  if(replacement===null){refused++;continue;}
  if(edit.fontMutation)resources.push(edit.fontMutation);
  out.splice(edit.at,1,...replacement);
 }
 return {out,resources,refused};
}
export function originalPlan(ops, edits) {
 const replacements=new Map(),resources=[];let refused=0;let next='end';const suffix=[];
 for(let i=ops.length-1;i>=0;i--){suffix[i]=next;if(barriers.has(ops[i].k))next='barrier';else if(shows.has(ops[i].k))next='show';}
 for(const edit of [...edits].sort((a,b)=>b.at-a.at)){
  const replacement=patch(ops[edit.at],edit,suffix[edit.at]);
  if(replacement===null){refused++;continue;}
  if(edit.fontMutation)resources.push(edit.fontMutation);
  replacements.set(edit.at,replacement);
 }
 const out=[];ops.forEach((op,index)=>{out.push(...(replacements.get(index)??[op]));});
 return {out,resources,refused};
}
