export function run(base,events){
 let revision=base.revision,value=base.value,draft=value,phase='clean',pending=null;
 const finish=()=>{if(pending && !pending.cancel && pending.receipt===revision && pending.value===value){pending=null;phase=draft===value?'clean':'dirty'}};
 for(const [kind,a,b,c,d] of events){
  if(kind==='change' && phase!=='conflict'){draft=a;if(!pending)phase=draft===value?'clean':'dirty'}
  else if(kind==='submit' && phase==='dirty' && !pending){pending={op:'op1',value:draft,baseRevision:revision,baseValue:value,receipt:null,cancel:false};phase='pending'}
  else if(kind==='receipt' && pending && a===pending.op && (!d || d===base.target)){if(b==='failed'){const stale=pending.baseRevision!==revision||pending.baseValue!==value;pending=null;phase=stale?'conflict':draft===value?'clean':'dirty'}else if(b==='applied'){pending.receipt=c;finish()}}
  else if(kind==='publish' && (!c || c===base.owner) && (!d || d===base.target)){if(pending){revision=a;value=b;finish()}else if(a!==revision || b!==value){if(phase==='clean'){revision=a;value=b;draft=b}else {revision=a;value=b;phase='conflict'}}}
  else if(kind==='cancel' && pending && a===pending.op)pending.cancel=true;
  else if(kind==='terminal' && pending && a===pending.op && pending.cancel){const stale=pending.baseRevision!==revision||pending.baseValue!==value;pending=null;phase=stale?'conflict':draft===value?'clean':'dirty'}
  else if(kind==='discard' && !pending){draft=value;phase='clean'}
 }
 return {draft,phase};
}
