export function applyResolved(state, plan) {
 if(state.revision!==plan.revision || !Array.isArray(plan.targets) || !plan.targets.length)return null;
 const ids=new Set(), output={...state.runs}, decoder=new TextDecoder('utf-8',{fatal:true});
 for(const target of plan.targets){
  if(ids.has(target.id)||state.runs[target.id]!==target.original||!target.edits.length)return null;ids.add(target.id);
  const bytes=Buffer.from(target.original,'utf8');let end=0,pieces=[];
  for(const edit of target.edits){
   if(!Number.isSafeInteger(edit.start)||!Number.isSafeInteger(edit.end)||edit.start<end||edit.end<=edit.start||edit.end>bytes.length)return null;
   try {const before=decoder.decode(bytes.subarray(end,edit.start)),selected=decoder.decode(bytes.subarray(edit.start,edit.end));if(selected!==edit.expected)return null;pieces.push(before,edit.replacement);}catch{return null;}
   end=edit.end;
  }
  try {pieces.push(decoder.decode(bytes.subarray(end)));}catch{return null;}
  output[target.id]=pieces.join('');
 }
 return output;
}
