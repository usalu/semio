const P="FILE", t0=Date.now();
await h.drop(P,".semio-world-3d-host"); const seen=[]; let last=null, done=null, prev=null;
while(Date.now()-t0<170000){ const s=await h.text(); const x=s.split("\n").filter(l=>/“|could|fail|mport|oading|refus|valid|still/i.test(l)&&!/cannot be|Import into|Nothing to show/.test(l)).join("|"); if(x!==last){seen.push([((Date.now()-t0)/1000).toFixed(1),x.slice(0,200)]); last=x;}
  const c=await h.canvas().count(); if(c && !/Importing|loading|Loading/.test(x)) { done=(Date.now()-t0)/1000; break; } if(/could not/.test(x)) break; await h.sleep(500);} 
await h.sleep(3000); await h.shot("102-SHOT"); return {done, seen};
