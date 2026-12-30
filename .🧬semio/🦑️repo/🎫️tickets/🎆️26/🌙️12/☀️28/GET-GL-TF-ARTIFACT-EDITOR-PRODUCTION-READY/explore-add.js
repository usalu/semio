page.setDefaultTimeout(5000);
const out=[];
for (const n of NAMES) {
  try {
    await page.mouse.click(300,330); await h.sleep(900);
    const before=await h.text(); if(!before.includes("\nADD\n")) { await page.keyboard.press("Escape"); await h.sleep(600); }
    const t=Date.now(); await page.getByRole("treeitem",{name:n,exact:true}).getByRole("button").click();
    let s=""; while(Date.now()-t<4000){ s=await h.text(); if(s.includes("PROPERTIES")) break; await h.sleep(20);} const ms=Date.now()-t; await h.sleep(900);
    s=await h.text(); const i=s.indexOf("PROPERTIES"); await h.shot("23-"+n.replaceAll(" ","-"));
    out.push([n,ms,i<0?"NO PROPERTIES":s.slice(i+11,s.indexOf("DOCUMENT\n",i)).replaceAll("\n","/").slice(0,330)]);
  } catch(e) { out.push([n,"ERR "+String(e.message).slice(0,200)]); await h.shot("23-ERR-"+n.replaceAll(" ","-")); }
}
return out;
