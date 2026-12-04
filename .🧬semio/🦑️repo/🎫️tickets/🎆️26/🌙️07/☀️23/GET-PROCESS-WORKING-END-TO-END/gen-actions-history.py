exec(open('actions-lib.py').read())
wait()
J=lambda v: json.dumps(v)
PT="(async()=>{const c=document.querySelector('.semio-world-3d-host canvas')||document.querySelector('canvas');const r=c.getBoundingClientRect();const cx=r.x+r.width/2,cy=r.y+r.height/2;const pts=[];for(let d=0;d<=Math.max(r.width,r.height)/2;d+=20)for(let k=0;k<16;k++){const a=k*Math.PI/8;pts.push([cx+d*Math.cos(a),cy+d*Math.sin(a)])}const p=pts.find(([x,y])=>x>r.x&&x<r.right&&y>r.y&&y<r.bottom&&(e=>e&&(e===c||e.contains(c)||c.contains(e)||!!e.closest('.semio-world-3d-host')))(document.elementFromPoint(x,y)));if(!p)throw new Error('no free canvas point');return JSON.stringify(p)})()"
H=("window.__hid=(id)=>document.getElementById('panel:framework.panel.history/framework.history.'+id);"
"window.__checkin=()=>{const e=window.__hid('checkin');return e?e.innerText.trim():null};"
"window.__cmds=()=>[...document.querySelectorAll('[data-slot=tree-item-row]')].filter(e=>/framework\\.history\\.entry\\./.test(e.id||'')).map(e=>e.innerText.split('\\n')[0].trim());"
"window.__alts=()=>[...document.querySelectorAll('[data-slot=tree-item-row]')].filter(e=>/framework\\.history\\.alternative\\./.test(e.id||'')).map(e=>({id:e.id.replace(/^.*framework\\.history\\.alternative\\./,''),text:e.innerText.replace(/\\n/g,' | ')}));"
"window.__insp=async()=>{await h.panel('Inspection');const t=h.text();const i=t.indexOf('Chat');return t.slice(i,i+220).replace(/\\n/g,'|')};"
"window.__worldSelection=()=>JSON.parse(document.querySelector('.semio-world-3d-host')?.dataset.selectionJson??'null');"
"window.__selrows=()=>[...document.querySelectorAll('[data-slot=tree-item-row][aria-selected=true]')].filter(e=>!/^action\\.|framework\\.history/.test(e.id||'')).map(e=>e.innerText.split('\\n')[0].trim());"
"window.__txt=()=>[...document.querySelectorAll('input[type=text]')];window.__fillLast=(v)=>{const ins=window.__txt();const el=ins[ins.length-1];if(!el)throw new Error('ASSERT no text input');h.setInput(el,v)};"
"window.__switch=async(id)=>{await h.panel('History');const row=[...document.querySelectorAll('[data-slot=tree-item-row]')].find(e=>(e.id||'').endsWith('framework.history.alternative.'+id));h.ok(row,'alternative row '+id);const b=[...row.querySelectorAll('button[data-slot=action]')].find(x=>/Switch/.test(x.innerText));h.ok(b,'alternative offers Switch: '+row.innerText);b.click();await h.wait(500)};"
"window.__nstep=async(n,ms,what)=>h.stepsNow(s=>s.n===n,ms,what);")
LONG=dict(timeoutMs=170000)
step("H0 demo loaded: 4 steps at 0.1740 m3","await h.actions();const s=await h.stepsNow(s=>s.n===4,150000,'demo steps');h.ok(Math.abs(s.vol-0.174)<1e-3,'initial '+h.json(s));"+H+"window.__v0=s.vol;return h.json(s)",**LONG)
step("H1 Add Step then History panel shows 1 uncommitted edit on Check In","await h.form('Add Step…');await h.exec();const s=await h.stepsNow(s=>s.n===5&&Number.isFinite(s.vol),90000,'five steps with a successful preview');window.__v5=s.vol;await h.panel('History');await h.until(()=>window.__checkin()==='Check In (1)',20000,'Check In (1)');return h.json([s,window.__checkin()])",**LONG)
step("H2 Commit Checkpoint resets uncommitted count and logs a Commit Checkpoint command row","await h.click('Commit Checkpoint');await h.until(()=>window.__checkin()==='Check In'&&window.__cmds().includes('Commit Checkpoint'),60000,'checkpoint committed in History panel');const s=h.steps();h.ok(s.n===5,'commit changed steps '+h.json(s));return h.json([window.__checkin(),window.__cmds().slice(0,4)])",**LONG)
step("H3 a step added after the checkpoint is uncommitted again","await h.form('Add Step…');await h.exec();const s=await window.__nstep(6,90000,'n=6');await h.panel('History');await h.until(()=>window.__checkin()==='Check In (1)',20000,'Check In (1) again');return h.json([s,window.__checkin()])",**LONG)
step("H4 Checkout Checkpoint returns the document to the checkpoint state","await h.click('Checkout Checkpoint');const s=await window.__nstep(5,90000,'back to 5 steps');h.ok(Math.abs(s.vol-window.__v5)<1e-4,'volume '+s.vol+' vs checkpoint '+window.__v5);await h.until(()=>window.__cmds().includes('Checkout Checkpoint'),60000,'Checkout Checkpoint command row');return h.json([s,window.__cmds().slice(0,4)])",**LONG)
step("H5 Create Alternative adds an alternative next to the main line","await h.panel('History');h.ok(window.__alts().length===0,'no alternatives yet '+h.json(window.__alts()));await h.click('Create Alternative');const a=await h.until(()=>{const x=window.__alts();return x.length===2?x:null},60000,'two alternatives in History panel');const trunk=a.find(x=>/^trunk-/.test(x.id));const alt=a.find(x=>!/^trunk-/.test(x.id));h.ok(trunk&&alt,'trunk and new alternative '+h.json(a));h.ok(/Current/.test(alt.text),'new alternative is current '+alt.text);h.ok(/Switch/.test(trunk.text),'main line offers Switch '+trunk.text);window.__trunk=trunk.id;window.__alt=alt.id;await h.until(()=>window.__cmds().includes('Create Alternative'),30000,'Create Alternative row');return h.json(a)",**LONG)
step("H6 two steps added on the alternative make it diverge from the main line","await h.form('Add Step…');await h.exec();await window.__nstep(6,90000,'alternative has 6 steps');await h.exec();const s=await window.__nstep(7,90000,'alternative has 7 steps');return h.json(s)",**LONG)
step("H7 Switch Alternative to the main line shows its 6 steps and marks it current","await window.__switch(window.__trunk);const s=await window.__nstep(6,90000,'main line has 6 steps');await h.panel('History');const a=await h.until(()=>{const x=window.__alts();const t=x.find(y=>y.id===window.__trunk);return t&&/Current/.test(t.text)?x:null},60000,'main line current');return h.json([s,a])",**LONG)
step("H8 Switch Alternative back to the alternative restores its 7 steps and marks it current","await window.__switch(window.__alt);const s=await window.__nstep(7,90000,'alternative has 7 steps');await h.panel('History');const a=await h.until(()=>{const x=window.__alts();const t=x.find(y=>y.id===window.__alt);return t&&/Current/.test(t.text)?x:null},60000,'alternative current');return h.json([s,a])",**LONG)
step("S1 clicking a step row selects it: row aria-selected and Inspection shows its ID","await h.panel('Artifact');await h.until(()=>h.find('Cut Lap Joint'),30000,'rows');await h.click('Cut Lap Joint');await h.until(()=>window.__selrows().includes('Cut Lap Joint'),20000,'row aria-selected');const t=await h.until(async()=>null,1,'x').catch(()=>null);await window.__insp();await h.until(()=>/ID: lap-joint-cut/.test(document.body.innerText),30000,'inspection of the selected step');return h.json(window.__selrows())")
step("S2 Clear Selection clears the row selection and the Inspection","await h.actions();await h.click('Clear Selection');await h.until(()=>/No selection/.test(document.body.innerText),30000,'Inspection says No selection');await h.panel('Artifact');h.ok(window.__selrows().length===0,'rows still selected '+h.json(window.__selrows()));return 'ok'")
step("S3 click the viewport","await h.actions();return 'v'",pointer=PT,settleMs=2500)
step("S4 the viewport pick selects the stock in the Inspection","await window.__insp();await h.until(()=>/ID: beam/.test(document.body.innerText),30000,'Inspection of the picked stock');return 'ok'")
step("S5 Clear Selection clears the viewport pick","await h.actions();await h.click('Clear Selection');await h.until(()=>/No selection/.test(document.body.innerText),30000,'Inspection says No selection');return 'ok'")
step("S6 Set Granularity geometry/face is accepted and picking still selects the stock","""
await h.actions();await h.form('Set Granularity…');
const ins=window.__txt();h.setInput(ins[0],'geometry');h.setInput(ins[1],'face');await h.wait(400);
const before=h.steps();await h.exec();
await h.until(()=>{const s=window.__worldSelection();return s?.selectionMode==='face'&&s.targets?.face},30000,'scene face picking');
h.ok(!h.notices().some(n=>/rror|ail|eclare/.test(n)),'error notice '+h.json(h.notices()));
h.ok(h.steps().n===before.n,'steps changed');
return h.json(h.notices());
""")
step("S7 click the viewport at face granularity","return 'v'",pointer=PT,settleMs=2500)
step("S8 face granularity pick selects the stock","""
const selected=await h.until(()=>{
  const s=window.__worldSelection(), id=s?.componentIds?.[0];
  return s?.selectionMode==='face'&&s.activeObjectId==='beam'&&s.componentIds.length===1&&Number.isInteger(id)&&s.selectedIds.includes('beam.face.'+id)?s:null;
},30000,'selected stock face');
await window.__insp();await h.until(()=>/ID: beam/.test(document.body.innerText),30000,'stock inspection for selected face');
await h.actions();await h.click('Clear Selection');
await h.until(()=>{
  const s=window.__worldSelection();
  return s&&s.selectedIds.length===0&&s.componentIds.length===0&&/No selection/.test(document.body.innerText);
},30000,'cleared face and inspection');
return h.json({stock:selected.activeObjectId,face:selected.componentIds[0]});
""")
step("S9 Set Granularity geometry/object restores the default granularity","await h.actions();await h.form('Set Granularity…');const ins=window.__txt();h.setInput(ins[0],'geometry');h.setInput(ins[1],'object');await h.wait(400);await h.exec();await h.wait(1500);return h.json(h.notices())")
step("S10 Set Selection Mode offers Single and Multiple and accepts geometry/Single","await h.actions();await h.form('Set Selection Mode…');const ins=window.__txt();h.setInput(ins[0],'geometry');const cb=[...document.querySelectorAll('[role=combobox]')].filter(b=>b.getAttribute('aria-label')!=='Example').pop();cb.click();await h.wait(600);const opts=[...document.querySelectorAll('[role=option]')].map(e=>e.innerText.trim());h.ok(opts.includes('Single')&&opts.includes('Multiple'),'modes '+h.json(opts));h.find('Single').click();await h.wait(500);const before=h.steps();await h.exec();await h.wait(1500);h.ok(!h.notices().some(n=>/rror|ail|eclare/.test(n)),'error notice '+h.json(h.notices()));h.ok(h.steps().n===before.n,'steps changed');return h.json(opts)")
step("S11 the picked stock is still selectable after the mode change","return 'v'",pointer=PT,settleMs=2500)
step("S12 pick after mode change selects the stock","await window.__insp();await h.until(()=>/ID: beam/.test(document.body.innerText),30000,'pick after mode change');return 'ok'")
step("B1 Select All selects the viewport's selectable target (hover primed, selection cleared first)","await h.actions();await h.click('Clear Selection');await h.until(()=>/No selection/.test(document.body.innerText),30000,'cleared');await h.click('Select All');await h.until(()=>!/No selection/.test(document.body.innerText),20000,'Select All produced a selection in the Inspection');return h.json(await window.__insp())")
step("B2 Copy with a selected step then Paste adds one more step","await h.panel('Artifact');window.__n0=h.steps().n;await h.click('Cut Lap Joint');await h.until(()=>window.__selrows().includes('Cut Lap Joint'),20000,'selected');await h.actions();await h.click('Copy');await h.wait(2000);await h.form('Paste…');await h.exec();const s=await window.__nstep(window.__n0+1,40000,'Paste added a step');return h.json(s)",timeoutMs=120000)
step("B3 Cut removes the selected step and Paste restores it","await h.panel('Artifact');const n=h.steps().n;await h.click('Drill Dowel Hole');await h.until(()=>window.__selrows().includes('Drill Dowel Hole'),20000,'selected');await h.actions();await h.click('Cut');await window.__nstep(n-1,40000,'Cut removed a step');await h.panel('Artifact');h.ok(!h.labels().includes('Drill Dowel Hole'),'row still present');await h.form('Paste…');await h.exec();await window.__nstep(n,40000,'Paste restored the step');return h.json(h.steps())",timeoutMs=170000)
save("process-actions-history.json")
