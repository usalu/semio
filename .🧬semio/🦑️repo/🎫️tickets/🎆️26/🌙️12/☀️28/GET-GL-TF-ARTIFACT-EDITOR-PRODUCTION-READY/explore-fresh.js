const fresh = async (opts) => { await h.open(opts); await h.start(); const t=Date.now(); while(Date.now()-t<90000){ const s=await h.text(); if(!s.includes("Cancel opening")&&!s.includes("Abbrechen")) break; await h.sleep(500);} await h.sleep(500); return (Date.now()-t)/1000; };
const item = (name) => page.getByRole("treeitem", { name, exact: true }).first();
