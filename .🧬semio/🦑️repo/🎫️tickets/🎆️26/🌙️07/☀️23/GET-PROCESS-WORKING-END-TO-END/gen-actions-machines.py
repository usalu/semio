import json,os,sys
exec(open('mlib.py').read())
G=os.path.abspath('🗑️generated');os.makedirs(G,exist_ok=True)
lib=open('actions-lib.py').read()
exec(lib)
J=lambda v: json.dumps(v)
EXT="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🧩️extensions/"
DIRS={"metal":"🔩️metal","wood":"🪵️wood","robotic":"🤖️robotic","concrete":"🧱️concrete"}
SEC={"metal":"METAL","wood":"WOOD","robotic":"ROBOTIC","concrete":"CONCRETE"}
def machines(ext):
    d=json.load(open(EXT+DIRS[ext]+"/🧩️component/🔣️.json"))
    return json.loads(d["manifest"]["topicContributions"][0]["payload"]["machinesJson"])
CANVAS="(async()=>{const c=document.querySelector('.semio-world-3d-host canvas')||document.querySelector('canvas');const r=c.getBoundingClientRect();const o=window.__m.offset();return JSON.stringify([r.x+r.width*(0.5+o[0]),r.y+r.height*(0.5+o[1])])})()"
OPEN="(async()=>{const e=document.querySelector('[role=combobox][aria-label=Example]');const r=e.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()"
def OPT(n): return "(async()=>{const e=await window.__h.until(()=>[...document.querySelectorAll('[role=option]')].find(e=>e.innerText.trim()===%s),8000,'option %s');const r=e.getBoundingClientRect();return JSON.stringify([r.x+r.width/2,r.y+r.height/2])})()"%(J(n),n)
LABEL="document.querySelector('[role=combobox][aria-label=Example]').innerText.trim()"
SETUP=("""window.__m={HDR:['METAL','CONCRETE','ROBOTIC','WOOD'],k:0,
OFFS:[[0,0],[-0.03,0.02],[0.03,-0.02],[-0.02,-0.03],[0.02,0.03],[-0.04,0],[0.04,0],[0,-0.04],[0,0.04],[-0.03,-0.02],[0.03,0.02]],
offset(){return this.OFFS[this.k%this.OFFS.length]},
util(){const e=document.querySelector('.semio-world-3d-host');return e&&e.dataset.selectionJson?JSON.parse(e.dataset.selectionJson).activeUtility:null},
installed(){const l=window.__h.labels();const hdr=this.HDR.map(x=>l.indexOf(x)).filter(i=>i>=0);const end=hdr.length?Math.min(...hdr):l.length;return l.slice(0,end)},
async only(sec){const h=window.__h;let n=0;for(const s of document.querySelectorAll('[data-slot=tree-section-row]')){const nm=s.innerText.trim().split('\\n')[0].trim();if(!this.HDR.includes(nm))continue;const want=nm===sec;if((s.getAttribute('aria-expanded')==='true')!==want){s.click();n++;await h.wait(700)}}return n},
async install(label,sec){const h=window.__h;await h.panel('Workshop');await h.until(()=>h.find('Generic Saw'),30000,'workshop rows');if(this.installed().includes(label))return 'already';for(let i=0;i<3&&!h.find(label);i++){await this.only(sec);await h.wait(600)}if(!h.find(label))throw new Error('ASSERT row '+label+' missing; sections '+h.json([...document.querySelectorAll('[data-slot=tree-section-row]')].map(s=>s.innerText.trim().split('\\n')[0]+':'+s.getAttribute('aria-expanded')))+' labels '+h.json(h.labels().slice(0,60)));h.find(label).click();await h.until(()=>this.installed().includes(label),60000,label+' installed');return 'installed'},
async expandCat(sec){await this.only(sec)},
async arm(machine,cap,sec){const h=window.__h;await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue');await this.expandCat(sec);const lab=machine+' — '+cap;const find=()=>[...document.querySelectorAll('[data-slot=tree-label]')].find(e=>{const t=window.__h.nm(e);return t===lab||t.startsWith(lab+' needs')});const el=await h.until(find,30000,'catalogue row '+lab);const row=el.closest('[data-slot=tree-row-content]');const b=[...row.querySelectorAll('button')].find(b=>(b.getAttribute('aria-label')||b.innerText).trim()==='Place capability');if(!b)throw new Error('ASSERT not placeable: '+el.innerText.trim());b.click();await h.until(()=>this.util()==='placeCapability',20000,'armed '+lab);return lab},
async params(cap){const h=window.__h;if(!document.querySelector('input[aria-label="Kerf"]')){const b=h.find(cap);if(b)b.click();await h.until(()=>document.querySelector('input[aria-label="Kerf"]'),15000,'parameter rows of '+cap)}return true},
async snap(){const h=window.__h;await h.actions();return h.steps()},
async doc(){const h=window.__h;await h.actions();const s=h.steps();await h.panel('Artifact');return {steps:s,rows:h.labels(),picker:"""+LABEL+"""}}};""")
def settle(pred,what,ms=400000): return "let d;const t0=Date.now();while(Date.now()-t0<%d){try{d=await window.__m.doc();if(!/Loading document/.test(document.body.innerText)&&(%s))break}catch(e){}await h.wait(1000)}h.ok(d&&(%s),'timeout waiting for %s: '+h.json(d));"%(ms,pred,pred,what)
RESULTS=[]
SECOF={}
for _e in ('metal','wood','robotic','concrete'):
    for _m in machines(_e): SECOF[_m['label']]=SEC[_e]
def apply(tag,machine,cap,kind):
    st="h.ok(a.n===b.n+1,'step count '+h.json([b,a]));"
    if kind=="embed": vol="h.ok(Math.abs(a.vol-b.vol)<=1e-9*Math.max(1e-9,Math.abs(b.vol)),'embedded fastener must not change the volume '+h.json([b,a]));"
    elif kind=="attach": vol="h.ok(a.vol>b.vol*(1+1e-5),'attach must add volume '+h.json([b,a]));"
    else: vol="h.ok(a.vol<b.vol*(1-1e-5),'%s must remove volume '+h.json([b,a]));"%kind
    step(tag+"a arm %s — %s from the Catalogue (Place capability)"%(machine,cap),"window.__b=await window.__m.snap();await window.__m.arm(%s,%s,%s);const s=await window.__m.snap();h.ok(s.n===window.__b.n&&Math.abs(s.vol-window.__b.vol)<=1e-6*Math.max(1e-9,Math.abs(window.__b.vol)),'arming changed the document '+h.json(s));return h.json({before:window.__b,util:window.__m.util()})"%(J(machine),J(cap),J(SECOF.get(machine,'none'))),timeoutMs=90000)
    step(tag+"b click the workpiece in the viewport to commit","return 'commit '+h.json(window.__m.offset())",pointer=CANVAS,settleMs=3500)
    step(tag+"b2 click again only when the placement is still armed","return 'retry '+window.__m.util()",pointer=CANVAS2,settleMs=2500)
    step(tag+"c %s — %s adds one step and %s the volume"%(machine,cap,"adds to" if kind=="attach" else "keeps" if kind=="embed" else "removes from"),"const b=window.__b;let a;try{a=await h.stepsNow(s=>s.n===b.n+1,90000,'one placed step')}catch(e){throw new Error('no step added: util='+window.__m.util()+' '+h.json(window.__m.snap?await window.__m.snap():null)+' notices='+h.json(h.notices())+' :: '+String(e).slice(0,300))}await h.until(()=>window.__m.util()==='select',20000,'utility back to select');await h.wait(1200);a=h.steps();"+st+vol+"window.__m.k=0;return h.json({machine:%s,cap:%s,before:b,after:a,dVol:+(a.vol-b.vol).toFixed(6)})"%(J(machine),J(cap)),timeoutMs=150000)
CANVAS2="(async()=>{const c=document.querySelector('.semio-world-3d-host canvas')||document.querySelector('canvas');const r=c.getBoundingClientRect();const armed=window.__m.util()==='placeCapability';return JSON.stringify(armed?[r.x+r.width*0.5,r.y+r.height*0.5]:[r.x+4,r.y+4])})()"
def caps(ext):
    out=[]
    for m in machines(ext):
        for c in m["capabilities"]:
            r=c["recipe"]["recipe"]
            kind="embed" if m["label"]=="Screw Gun" else "attach" if r in("cylinderAttach","boxAttach") else ("drill" if r=="boreDrill" else "cut")
            out.append((m["label"],c["label"],kind))
    return out
def installs(ext,prefix):
    for i,m in enumerate(machines(ext)):
        step("%s%d install %s through its Workshop row"%(prefix,i,m["label"]),"const r=await window.__m.install(%s,%s);const inst=window.__m.installed();h.ok(inst.includes(%s),'installed list '+h.json(inst));return h.json([r,inst.length])"%(J(m["label"]),J(m["label"])),timeoutMs=90000)
def load_empty(tag):
    step(tag+"a navbar picker opens","return 'o'",pointer=OPEN,settleMs=1000)
    step(tag+"b navbar No example","return 'p'",pointer=OPT('No example'),settleMs=1000)
    step(tag+"c empty default document: Stock, 0 steps, 1 m3, generic machines only",settle("d.picker==='No example'&&d.steps&&d.steps.n===0&&Math.abs(d.steps.vol-1.0)<1e-3&&d.rows.includes('Stock')","empty default")+"await h.panel('Workshop');await h.until(()=>h.find('Generic Saw'),30000,'workshop');await h.wait(1500);const inst=window.__m.installed();h.ok(['Generic Saw','Generic Drill','Generic Attacher'].every(m=>inst.includes(m))&&inst.filter(x=>x!=='MACHINES').length===3,'only generic machines '+h.json(inst));return h.json({d:d.steps,inst})",timeoutMs=430000,capture=True,minCanvasPixels=200)
SETUPCALL="await h.actions();"+SETUP
def preamble(first_doc_assert):
    wait()
    step("M0 document loaded",SETUPCALL+first_doc_assert,timeoutMs=170000,capture=True,minCanvasPixels=200)
def assert_all_installed(names,tag):
    step(tag+" all %d machines of the group are installed in the Workshop"%len(names),"await h.panel('Workshop');await h.until(()=>h.find('Generic Saw'),30000,'workshop');await h.wait(1000);const inst=window.__m.installed();const miss=%s.filter(m=>!inst.includes(m));h.ok(!miss.length,'missing '+h.json(miss)+' in '+h.json(inst));return h.json(inst)"%J(names))
def fileinput(accept): return "[...document.querySelectorAll('#__file-input')].filter(i=>i.accept.includes(%s)).pop()"%J(accept)
def writefile(name,data):
    p=G+"/"+name;open(p,"wb").write(data);return p
def load_stock(tag,fmt,w,d,h):
    name="m-%s-%gx%gx%g.%s"%(tag.replace('.',''),w,d,h,fmt)
    path=writefile(name,{"obj":obj,"stl":stl,"step":step_box}[fmt](w,d,h))
    vol=w*d*h
    step(tag+"a Load Model %s opens the file request"%fmt.upper(),"const b=window.__fileReq.length;await h.actions();await h.click('Load Model…');await h.until(()=>window.__fileReq.length>b&&[...document.querySelectorAll('#__file-input')].some(e=>e.accept.includes('.stp')),240000,'file request after a single click');return 'input ready'",timeoutMs=260000)
    step(tag+"a2 choose the %s file"%fmt.upper(),"return 'chosen'",timeoutMs=60000)
    S[-1]["files"]={"selectorJs":fileinput(".stp"),"paths":[path]}
    step(tag+"b imported %s stock %gx%gx%g m has 0 steps and volume %.4g m3"%(fmt.upper(),w,d,h,vol),settle("d.steps&&d.steps.n===0&&Math.abs(d.steps.vol-%r)<=Math.max(0.01*%r,%r)"%(vol,vol,6e-5 if vol>=5e-5 else 0),"imported volume %r"%vol)+"window.__m.k=0;return h.json({d:d.steps,expected:%r,notices:h.notices()})"%vol,timeoutMs=430000,capture=True,minCanvasPixels=100)
OVER={"Chain Saw":(0.2,0.2,0.1),"Core Drill":(0.15,0.15,0.1),"Mag Drill":(0.06,0.06,0.01),"Screw Gun":(0.03,0.03,0.055),"Anchor Setter":(0.025,0.025,0.075),"Surface Grinder":(0.025,0.025,0.025),"Rotary Hammer":(0.03,0.03,0.015),"Generic Saw":(0.15,0.15,0.06),"Generic Drill":(0.15,0.15,0.06),"Generic Attacher":(0.15,0.15,0.06),"Wall Saw":(0.04,0.04,0.02),"Doweling Jig":(0.04,0.04,0.02),"Chop Saw":(0.04,0.04,0.0065),"6-Axis Robotic Mill":(0.04,0.04,0.02)}
def dims_for(m):
    return OVER.get(m,(0.04,0.04,0.018))
def group(tag,machs_caps):
    for i,(m,c,k) in enumerate(machs_caps):
        t="%s.%02d"%(tag,i)
        step(t+"0 release any armed placement","return String(window.__m.util())",keys=["Escape"],settleMs=800)
        w,d,h=dims_for(m)
        load_stock(t+"L","step",w,d,h)
        if not m.startswith("Generic"):
            step(t+"I install %s through its Workshop row"%m,"const r=await window.__m.install(%s,%s);const inst=window.__m.installed();h.ok(inst.includes(%s),'installed list '+h.json(inst));return h.json([r,inst.length])"%(J(m),J(SECOF[m]),J(m)),timeoutMs=90000)
        apply(t,m,c,k)
def pick(ext,*labels):
    return [x for x in caps(ext) if x[0] in labels]
def scenario_wood():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');const d=await window.__m.doc();h.ok(d.rows.includes('Timber Beam'),'demo '+h.json(d));return h.json(d)")
    group("W",[x for x in caps("wood") if x[0]!="Screw Gun"]+[("Generic Saw","Cut","cut"),("Generic Drill","Drill","drill"),("Generic Attacher","Attach","attach")])
    save("process-actions-machines.json")
def scenario_metal():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
    group("T",caps("metal"))
    save("process-actions-machines-metal.json")
def scenario_concrete():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
    group("C",caps("concrete"))
    save("process-actions-machines-concrete.json")
def scenario_robotic():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');return h.json(await window.__m.doc())")
    group("R",caps("robotic"))
    save("process-actions-machines-robotic.json")
def scenario_update():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');const d=await window.__m.doc();h.ok(Math.abs(d.steps.vol-0.174)<1e-3,'demo '+h.json(d));return h.json(d)")
    S.append({"name":"U0 reload the Timber Beam Joinery example","js":"(async()=>{const h=window.__h;await h.form('Set Active Example…');await h.pick('Timber Beam Joinery');await h.exec();let d;const t0=Date.now();while(Date.now()-t0<300000){try{d=await window.__m.doc();if(!/Loading document/.test(document.body.innerText)&&d.steps&&d.steps.n===4&&Math.abs(d.steps.vol-0.174)<1e-3&&d.rows.includes('Timber Beam'))break}catch(e){}await h.wait(1000)}h.ok(d&&d.steps&&d.steps.n===4&&Math.abs(d.steps.vol-0.174)<1e-3,'timber '+h.json(d));return h.json(d.steps)})()","settleMs":300,"timeoutMs":330000})
    INS="await h.panel('Workshop');await h.until(()=>h.find(%s),30000,'row');h.find(%s).click();await h.wait(1200);await h.panel('Inspection');await h.until(()=>document.querySelector('input[aria-label=Label]'),20000,'inspection label');await window.__m.params('CROSSCUT');"
    step("U1 Catalogue: Circular Saw Crosscut is not placeable on the 300 mm timber beam","await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue');const t=document.body.innerText.replace(/\\s+/g,' ');h.ok(t.includes('Circular Saw — Crosscut needs stock height ≤ 65mm (have 300mm)'),'expected rule note '+t.slice(0,600));return 'blocked'")
    step("U2 select Circular Saw in the Workshop: Inspection shows its label and parameters",INS%(J("Circular Saw"),J("Circular Saw"))+"const v=n=>document.querySelector('input[aria-label=\"'+n+'\"]').value;h.ok(document.querySelector('input[aria-label=Label]').value==='Circular Saw'&&+v('Max Cut Depth')===0.065&&+v('Kerf')===0.002&&+v('Blade Diameter')===0.184,'parameters');return 'ok'")
    step("U3 edit Max Cut Depth 0.065 -> 0.35 and Kerf 0.002 -> 0.1 (updateWorkshopMachine)","const e=document.querySelector('input[aria-label=\"Max Cut Depth\"]');h.setInput(e,0.35);await h.until(()=>+document.querySelector('input[aria-label=\"Max Cut Depth\"]').value===0.35,20000,'kept');await h.wait(3000);const k=document.querySelector('input[aria-label=\"Kerf\"]');h.setInput(k,0.1);await h.until(()=>+document.querySelector('input[aria-label=\"Kerf\"]').value===0.1,20000,'kerf kept');await h.wait(3000);return 'edited'")
    step("U4 the edit lifts the rule note: Catalogue row Circular Saw — Crosscut is now placeable","await h.panel('Catalogue');await h.until(()=>h.find('Generic Saw — Cut'),30000,'catalogue');await window.__m.expandCat();await h.until(()=>{const el=[...document.querySelectorAll('[data-slot=tree-label]')].find(e=>e.innerText.trim().startsWith('Circular Saw — Crosscut'));return el&&!/needs/.test(el.innerText)},40000,'rule note gone');const l=h.labels().filter(x=>x.startsWith('Circular Saw'));return h.json(l)",timeoutMs=80000)
    step("U5 edit Label to Circular Saw Pro","await h.panel('Workshop');h.find('Circular Saw').click();await h.wait(1200);await h.panel('Inspection');await h.until(()=>document.querySelector('input[aria-label=Label]'),20000,'label');h.setInput(document.querySelector('input[aria-label=Label]'),'Circular Saw Pro');await h.panel('Workshop');await h.until(()=>window.__m.installed().includes('Circular Saw Pro')&&!window.__m.installed().includes('Circular Saw'),30000,'renamed');return h.json(window.__m.installed())")
    step("U6 the renamed machine keeps the edited parameter","h.find('Circular Saw Pro').click();await h.wait(1200);await h.panel('Inspection');await window.__m.params('CROSSCUT');await h.until(()=>document.querySelector('input[aria-label=\"Max Cut Depth\"]'),20000,'param');h.ok(+document.querySelector('input[aria-label=\"Max Cut Depth\"]').value===0.35&&+document.querySelector('input[aria-label=\"Kerf\"]').value===0.1,'params');return 'ok'")
    apply("U7","Circular Saw Pro","Crosscut","cut")
    step("U8 Undo of the placement leaves the edited machine in place","await h.panel('History');await h.click('Undo');await h.stepsNow(s=>s.n===4,150000,'n=4');await h.panel('Workshop');await h.until(()=>window.__m.installed().includes('Circular Saw Pro'),30000,'machine kept');return h.json(h.steps())",timeoutMs=170000)
    save("process-actions-machines-update.json")
def request_steps(name,btn,acc,paths):
    step(name,"await h.until(()=>!/Loading document|Replaying|Cancel replay/.test(document.body.innerText),60000,'idle before the request');await h.wait(2000);const b=window.__fileReq.length;await h.actions();await h.click(%s);await h.until(()=>window.__fileReq.length>b&&[...document.querySelectorAll('#__file-input')].some(e=>e.accept.includes(%s)),240000,'file request after a single click');return 'input ready'"%(J(btn),J(acc)),timeoutMs=260000)
    step(name+" (choose file)","return 'chosen'",timeoutMs=60000)
    S[-1]["files"]={"selectorJs":fileinput(acc),"paths":paths}
def scenario_import():
    S.clear();preamble("await h.stepsNow(s=>s.n===4,150000,'demo steps');const d=await window.__m.doc();return h.json(d)")
    cases=[("obj",obj(0.3,0.2,0.1),0.006,"OBJ"),("stl",stl(0.5,0.2,0.1),0.01,"STL")]
    for fmt,data,vol,F in cases:
        path=writefile("m-import-valid.%s"%fmt,data)
        request_steps("I-%s-1 Load Model opens the request for %s"%(fmt,F),"Load Model…",".stp",[path])
        step("I-%s-2 valid %s imported: stock replaces the document, 0 steps, volume %g m3"%(fmt,F,vol),settle("d.steps&&d.steps.n===0&&Math.abs(d.steps.vol-%r)<=Math.max(0.01*%r,6e-5)"%(vol,vol),"valid %s"%F)+"window.__ref=d;return h.json({d,notices:h.notices()})"%(),timeoutMs=430000,capture=True,minCanvasPixels=100)
        gpath=writefile("m-import-garbage.%s"%fmt,("this is not a %s file\n"%F).encode()*8)
        request_steps("I-%s-3 Load Model request for a garbage %s"%(fmt,F),"Load Model…",".stp",[gpath])
        step("I-%s-4 garbage %s is refused with a notice and the document is unchanged"%(fmt,F),"let n=[];const t0=Date.now();while(Date.now()-t0<60000){n=h.notices().filter(t=>/cannot be imported|nicht importieren/.test(t));if(n.length)break;await h.wait(500)}h.ok(n.length,'no refusal notice: '+h.json(h.notices()));await h.wait(1500);const d=await window.__m.doc();h.ok(h.json(d)===h.json(window.__ref),'document changed '+h.json(d)+' vs '+h.json(window.__ref));return h.json({n,d})",timeoutMs=120000)
    step("I-obj-5 release any armed placement","return String(window.__m.util())",keys=["Escape"],settleMs=800)
    path=writefile("m-import-valid.obj",obj(0.3,0.2,0.1))
    request_steps("I-obj-6 Load Model request for the valid OBJ again","Load Model…",".stp",[path])
    step("I-obj-7 OBJ stock is back",settle("d.steps&&d.steps.n===0&&Math.abs(d.steps.vol-0.006)/0.006<0.01","obj again")+"return h.json(d.steps)",timeoutMs=430000)
    apply("I-obj-8","Generic Saw","Cut","cut")
    demo=demo_dsl()
    for fmt,valid,mime in [("txt",demo.encode(),"text"),("json",json.dumps({"artifactJson":demo}).encode(),"json")]:
        vp=writefile("m-import-valid.%s"%fmt,valid);gp=writefile("m-import-garbage.%s"%fmt,b"\x00\x01 not a document {{{ \n"*4)
        for btn,acc in [("Load Model…","."+fmt)]:
            for kind,path in [("valid",vp),("garbage",gp)]:
                request_steps("I-%s %s %s via %s request"%(fmt,kind,fmt.upper(),btn),btn,acc,[path])
                step("I-%s %s %s via %s: result is either an import or a refusal notice, never silent"%(fmt,kind,fmt.upper(),btn),"let n=[];const t0=Date.now();const ref=window.__ref;while(Date.now()-t0<30000){n=h.notices().filter(t=>/cannot be imported|nicht importieren|import/i.test(t));if(n.length)break;const d=await window.__m.doc();if(h.json(d)!==h.json(ref))break;await h.wait(500)}const d=await window.__m.doc();const changed=h.json(d)!==h.json(ref);h.ok(n.length||changed,'silent no-op: notices '+h.json(h.notices())+' doc '+h.json(d));return h.json({n,changed,d})",timeoutMs=90000)
    save("process-actions-machines-import.json")
def scenario_screw():
    S.clear();preamble("return 'ok'")
    group("Z",[x for x in caps("wood") if x[0]=="Screw Gun"])
def scenario_all():
    parts=[]
    for f in (scenario_wood,scenario_metal,scenario_concrete,scenario_robotic,scenario_import,scenario_screw,scenario_update):
        f();parts.append(list(S))
    out=list(parts[0])
    for p in parts[1:]: out+=p[2:]
    json.dump(out,open("process-actions-machines-all.json","w"),ensure_ascii=False,indent=1)
    print(len(out),"steps")
if __name__=="__main__":
    scenario_all()
