export default async (b, [port, fix, prefix]) => {
  const out = {};
  for (const [w, h] of [[1440, 900], [1280, 800], [1024, 768], [375, 812]]) {
    await b.size(w, h);
    await b.open(`http://localhost:${port}/block3d/`);
    for (const locale of ["en", "de"]) {
      await b.evaluate(`(()=>{const c=[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='${locale.toUpperCase()}');c?.click();return !!c})()`);
      await b.sleep(2500);
      if (fix === "fix") await b.evaluate(`document.querySelectorAll('button[data-tab-id]').forEach(el=>{if(el.style.maxInlineSize)el.style.maxInlineSize='max(2.75rem, min(12rem, calc(100cqi - 2 * var(--tab-arrow-room, 2rem))))'})`);
      await b.sleep(800);
      const rows = await b.evaluate(`(()=>[...document.querySelectorAll('button[data-tab-id]')].filter(e=>e.getBoundingClientRect().width>0).map(e=>{const l=e.querySelector('[data-slot="inline-label"]'),r=e.getBoundingClientRect(),row=e.closest('[data-slot$="-tabs"]');return {slot:e.dataset.slot,t:l?l.textContent:e.getAttribute('aria-label'),w:Math.round(r.width),cut:l&&l.getBoundingClientRect().width>0?l.scrollWidth-l.clientWidth:null,x:Math.round(r.left),y:Math.round(r.top),over:row?row.scrollWidth-row.clientWidth:0}}))()`);
      const lang = await b.evaluate(`document.documentElement.lang`);
      console.log(`${port}${fix ?? ""} ${w} ${locale}/${lang}:`, rows.map(r => `${r.t}=${r.w}${r.cut > 0 ? "!cut" + r.cut : ""}${r.over > 1 ? "~over" + r.over : ""}${r.slot === "panel-tab-button" ? "" : "(" + r.slot.replace("-tab-button", "") + ")"}`).join(" "));
      if (prefix) await b.shot(`${prefix}-${w}-${locale}.png`);
    }
  }
};
