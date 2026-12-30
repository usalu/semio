const timeline = async (act, ms=45000, name) => {
  const base = new Set((await h.text()).split("\n")); const t=Date.now(); await act(); const seen=[]; let prev=new Set(base); let pc=null;
  while(Date.now()-t<ms){ const lines=new Set((await h.text()).split("\n").filter(x=>x.trim())); const add=[...lines].filter(x=>!prev.has(x)), del=[...prev].filter(x=>x.trim()&&!lines.has(x));
    const c=h.canvas(); let cs="nocanvas"; if(await c.count()){ const b=await c.screenshot({timeout:2000}).catch(()=>null); if(b){cs = pc&&b.equals(pc)?"same":"changed"; pc=b;} else cs="detached"; }
    if(add.length||del.length||cs!=="same") seen.push([((Date.now()-t)/1000).toFixed(1), cs, add.slice(0,6).join("|"), del.slice(0,6).join("|")]); prev=lines; await h.sleep(500); }
  if(name) await h.shot(name); return seen;
};
