import os
exec(open('actions-lib.py').read())
LONG=dict(timeoutMs=170000)
G=os.path.abspath("🗑️generated"); os.makedirs(G,exist_ok=True)
ARCHIVE=G+"/he-document.semio-archive"
H=r"""
const R=(re)=>[...document.querySelectorAll('[data-slot=tree-item-row]')].filter(e=>re.test(e.id||''));
window.__he={
 lab:(e)=>e.innerText.split('\n')[0].trim(),
 cmdRows:()=>R(/history\/(framework\.history\.commands␟)?framework\.history\.entry\.\d+$/),
 cmds(){return this.cmdRows().map(this.lab)},
 steps(){return this.cmdRows().filter(e=>/^Create step/.test(this.lab(e)))},
 muts:()=>R(/history\/framework\.history\.mutation\./),
 alts:()=>R(/history\/(framework\.history\.alternatives␟)?framework\.history\.alternative\./).map(e=>e.innerText.replace(/\n/g,' | ')),
 band:()=>document.querySelector('[data-semio-time-travel]'),
 stage(){const b=this.band();return b?b.getAttribute('data-semio-time-travel'):null},
 status:()=>{const e=document.querySelector('[id$="framework.history.timeTravel.status"]');return e?e.innerText.trim():null},
 ctl:(id)=>document.getElementById(id),
 dis:(id)=>{const b=document.getElementById(id);return !b||b.getAttribute('aria-disabled')==='true'||b.disabled},
 async press(id,ms=60000){await h.until(()=>!this.dis(id),ms,'enabled control '+id);document.getElementById(id).click();await h.wait(600)},
 async stageIs(s,ms=120000){return h.until(()=>this.stage()===s,ms,'stage '+s+' now '+this.stage())},
 async noBand(ms=60000){return h.until(()=>this.band()===null,ms,'band gone '+this.stage())},
 act(row,label){const b=[...row.querySelectorAll('button,[role=button]')].find(x=>(x.getAttribute('aria-label')||x.innerText||'').trim()===label);if(!b)throw new Error('ASSERT no row action '+label+' in '+row.innerText.replace(/\n/g,'|'));return b},
 async collapseAll(){for(const r of this.cmdRows()){if(r.getAttribute('aria-expanded')==='true'){r.querySelector('button').click();await h.wait(400)}}},
 async openStep(which){await this.collapseAll();const s=this.steps();h.ok(s.length>=1,'step rows '+this.cmds());const r=which==='newest'?s[0]:s[s.length-1];if(r.getAttribute('aria-expanded')==='false'){r.querySelector('button').click()}const m=await h.until(()=>this.muts()[0],20000,'mutation row');return m},
 async beginEdit(which){const m=await this.openStep(which);const b=this.act(m,'Edit');h.ok(b.getAttribute('aria-disabled')!=='true'&&!b.disabled,'Edit refused '+m.innerText);b.click();await this.stageIs('editing',90000);await h.until(()=>document.querySelector('[id$="framework.history.editor.target"]'),30000,'editor target');await h.wait(800)},
 inp:(re)=>[...document.querySelectorAll('input')].find(e=>re.test(e.id||'')),
 type(el,v){const s=Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set;el.focus();s.call(el,String(v));el.dispatchEvent(new Event('input',{bubbles:true}));el.dispatchEvent(new Event('change',{bubbles:true}));el.blur()},
 async widen(w){const t=await h.until(()=>this.inp(/editor\.input\.step\.measure$/),20000,'measure input');const cur=t.value;h.ok(/"width":[0-9.]+/.test(cur),'measure json '+cur);h.setInput(t,cur.replace(/"width":[0-9.]+/,'"width":'+w));await h.wait(2500)},
 dbtn:(d,l)=>[...d.querySelectorAll('button')].find(b=>b.innerText.trim().split('\n')[0].trim()===l),
 dlg:()=>document.querySelector('[role=dialog]'),
 dumpAlts(){return h.json(this.alts())},
 async vol(pred,ms=120000,what='volume'){return h.until(()=>{const s=h.steps();return s&&pred(s)?s:null},ms,what)}
};"""
wait()
step("HE0 demo loaded: 4 steps, 0.1740 m3, History panel read","await h.actions();const s=await h.stepsNow(s=>s.n===4,150000,'demo steps');h.ok(Math.abs(s.vol-0.174)<1e-3,'initial '+h.json(s));"+H+"await h.panel('History');await h.until(()=>document.querySelector('[id$=\"framework.history.filter.control\"]'),30000,'filter control');for(const l of ['Undo','Redo','Commit Checkpoint','Create Alternative','Check In'])h.ok(h.find(l),'History panel lacks '+l);h.ok(!window.__he.band(),'band present at start');return h.json([s,window.__he.cmds()])",**LONG)
step("HE1 two Add Step and a checkpoint appear as command rows","await h.form('Add Step…');await h.exec();await h.stepsNow(s=>s.n===5,90000,'5');await h.exec();const s=await h.stepsNow(s=>s.n===6,90000,'6');window.__v6=s.vol;await h.actions();h.click('Commit Checkpoint');await h.panel('History');await h.until(()=>window.__he.cmds().includes('Commit Checkpoint'),60000,'checkpoint row');await h.until(()=>window.__he.steps().length===2,30000,'two Create step rows');return h.json([s,window.__he.cmds()])",**LONG)
step("HF1 setHistoryCommandFilter Only Mutations keeps exactly the two Create step rows","await h.panel('History');const cb=document.querySelector('[id$=\"framework.history.filter.control\"]');cb.click();const o=await h.until(()=>h.find('Only Mutations'),8000,'option');o.click();await h.until(()=>{const c=window.__he.cmds();return c.length===2&&c.every(x=>/^Create step/.test(x))},20000,'only mutations rows '+h.json(window.__he.cmds()));h.ok(h.steps().n===6,'doc changed');return h.json(window.__he.cmds())")
step("HF2 setHistoryCommandFilter Without Mutations hides Create step rows but keeps the checkpoint","const cb=document.querySelector('[id$=\"framework.history.filter.control\"]');cb.click();const o=await h.until(()=>h.find('Without Mutations'),8000,'option');o.click();await h.until(()=>{const c=window.__he.cmds();return c.length>=2&&c.includes('Commit Checkpoint')&&!c.some(x=>/^Create step/.test(x))},20000,'without mutations '+h.json(window.__he.cmds()));h.ok(h.steps().n===6,'doc changed');return h.json(window.__he.cmds())")
step("HF3 filter All shows every row again","const cb=document.querySelector('[id$=\"framework.history.filter.control\"]');cb.click();const o=await h.until(()=>h.find('All'),8000,'option');o.click();await h.until(()=>{const c=window.__he.cmds();return c.includes('Commit Checkpoint')&&c.filter(x=>/^Create step/.test(x)).length===2},20000,'all rows '+h.json(window.__he.cmds()));return h.json(window.__he.cmds())")
step("HE2 Edit on the newest Create step: historyEditBegin enters the editing stage, Accept refused while unchanged","await window.__he.beginEdit('newest');h.ok(window.__he.status()&&/Editing a mutation/.test(window.__he.status()),'status '+window.__he.status());h.ok(!window.__he.dis('ui.timeTravel.discard')&&!window.__he.dis('ui.timeTravel.exit'),'band controls');const a=document.querySelector('[id$=\"framework.history.editor.accept\"]');h.ok(a&&a.disabled,'editor Accept enabled before any change');return window.__he.dump?'':h.json([window.__he.stage(),window.__he.status()])",**LONG)
step("P0 discard","await window.__he.press('ui.timeTravel.discard');await h.wait(2000);return window.__he.stage()")
step("P1 begin widen accept finalize","await window.__he.beginEdit('newest');await window.__he.widen(0.1);await window.__he.press('ui.timeTravel.accept');await window.__he.stageIs('reviewing',120000);await h.until(()=>/Ready to finalize/.test(window.__he.status()||''),60000,'ready');await window.__he.press('shell.time-travel.finalize');await window.__he.stageIs('choosing',30000);const d=await h.until(()=>window.__he.dlg(),20000,'dialog');window.__he.type(d.querySelector('input#name'),'Wide cut');await h.wait(500);window.__he.dbtn(d,'New alternative').click();return 'clicked'",timeoutMs=170000)
step("P2 sample 100s","const out=[];const t0=Date.now();while(Date.now()-t0<100000){const s=document.body.innerText.match(/(\\d+)\\/(\\d+) Steps · ([\\d.]+)/);out.push(((Date.now()-t0)/1000|0)+'s stage='+window.__he.stage()+' status='+window.__he.status()+' dlg='+!!window.__he.dlg()+' steps='+(s&&s[0])+' notices='+h.json(h.notices()));await h.wait(5000)}return out.join(' ## ')+' BODY '+h.text().slice(0,900).replace(/\\n/g,'|')",timeoutMs=170000)
save("process-actions-hprobe.json")
