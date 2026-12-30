const base=await h.canvas().screenshot({timeout:1500}).catch(()=>null); const t0=Date.now(); await h.drop("FILE",".semio-world-3d-host");
const events=[]; let last=null, shown=null, prev=null;
while(Date.now()-t0<LIMIT){ const s=await h.text().catch(()=>"(text timeout)"); const x=s.split("\n").filter(l=>/“|fail|mport|oading|refus|could not be (opened|loaded)|Saving|Unsaved/i.test(l)&&!/cannot be|Import into|Nothing to show|This view/.test(l)).join("|"); const at=((Date.now()-t0)/1000).toFixed(1);
  if(x!==last){events.push([at,x.slice(0,200)]); last=x;}
  if(await h.canvas().count() && shown===null){ const c=await h.canvas().screenshot({timeout:1500}).catch(()=>null); if(c && (!base||!c.equals(base))) { shown=at; events.push([at,"CANVAS CHANGED"]); await h.shot("SHOT-first"); } }
  if(shown && !/mport|oading/.test(x) && Date.now()-t0 > Number(shown)*1000+8000) break; await h.sleep(400);}
await h.shot("SHOT-end"); return events;
