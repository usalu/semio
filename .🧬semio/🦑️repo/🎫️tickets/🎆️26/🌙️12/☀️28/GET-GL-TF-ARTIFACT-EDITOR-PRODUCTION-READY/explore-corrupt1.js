const M="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/fixtures/malformed";
await h.drop(M+"/NAME",".semio-world-3d-host"); const t=Date.now(), seen=[]; let last=null;
while(Date.now()-t<20000){ const s=await h.text(); const x=s.slice(0,s.indexOf("Outliner")).split("\n").filter(l=>/“|could|fail|mport|refus|valid/i.test(l)).join("|"); if(x!==last){seen.push([((Date.now()-t)/1000).toFixed(1),x]); last=x;} await h.sleep(200);} 
await h.shot("101-NAME"); return seen;
