page.setDefaultTimeout(8000);
const A="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/🗑️generated/acceptance";
const M="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️24/GET-GL-TF-ARTIFACT-EDITOR-PRODUCTION-READY/fixtures/malformed";
const fs=await import("node:fs");
const facts=async()=>{const t=await h.text(); const m=t.slice(0,t.indexOf("Outliner")); return m.split("Viewer\n⌘️⌥️V")[1]?.trim().replaceAll("\n"," / ").slice(0,300)??""};
const open=async(files,how,shot,wait=15000)=>{ const t=Date.now(); const before=await h.canvas().screenshot({timeout:1500}).catch(()=>null);
  if(how==="drop"){ await page.evaluate((fl)=>{const tr=new DataTransfer(); for(const [n,d] of fl) tr.items.add(new File([Uint8Array.from(atob(d),c=>c.charCodeAt(0))],n)); const el=document.querySelector("[data-surface-role] canvas")??document.querySelector(".semio-world-3d-host")??document.body; for(const type of ["dragenter","dragover","drop"]) el.dispatchEvent(new DragEvent(type,{bubbles:true,cancelable:true,dataTransfer:tr}));}, files.map(f=>[f.split("/").pop(), fs.readFileSync(f).toString("base64")])); }
  else { const ch=page.waitForEvent("filechooser",{timeout:8000}); await page.getByRole("tabpanel",{name:"Inspector"}).getByRole("button",{name:"Open files",exact:true}).click(); await (await ch).setFiles(files); }
  await h.sleep(1000); await h.shot(shot+"-1s");
  let msgs=[], canvasAt=null; const seen=new Set();
  while(Date.now()-t<wait){ const x=await facts(); if(x&&!seen.has(x)){seen.add(x); msgs.push([((Date.now()-t)/1000).toFixed(1),x]);} const c=await h.canvas().screenshot({timeout:1500}).catch(()=>null); if(c&&(!before||!c.equals(before))&&canvasAt===null) canvasAt=((Date.now()-t)/1000).toFixed(1); await h.sleep(500);} 
  await h.shot(shot); return {shot, canvasChangedAt:canvasAt, msgs}; };
