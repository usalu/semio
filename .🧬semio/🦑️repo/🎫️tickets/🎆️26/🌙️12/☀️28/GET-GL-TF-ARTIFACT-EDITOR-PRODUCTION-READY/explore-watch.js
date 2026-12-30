const seen=[]; let last=null; const t0=Date.now(); let quietSince=Date.now(), prevShot=null;
while(Date.now()-t0<200000){ const s=await h.text(); const x=s.split("\n").filter(l=>/“|fail|mport|oading|refus|still|could not be (opened|loaded)|Opening/i.test(l)&&!/cannot be|Import into|Nothing to show|This view/.test(l)).join("|"); if(x!==last){seen.push([((Date.now()-t0)/1000).toFixed(1),x.slice(0,200)]); last=x;}
  const c=await h.canvas().screenshot({timeout:1500}).catch(()=>null); const same=c&&prevShot&&c.equals(prevShot); prevShot=c; if(!same||x) quietSince=Date.now(); if(Date.now()-quietSince>12000) break; if(/could not be/.test(x)) break; await h.sleep(1000);}
await h.sleep(2000); await h.shot("105-watch"); return {secs:(Date.now()-t0)/1000,seen};
