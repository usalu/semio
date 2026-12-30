"""🔬️ Copies a published bundle and splices logging into the library's picture keeper and tracker. Usage: python3 -I splice-thumbnail.py <bundle> <copy>"""
import glob, re, shutil, sys

shutil.rmtree(sys.argv[2], ignore_errors=True)
shutil.copytree(sys.argv[1], sys.argv[2])
for path in glob.glob(sys.argv[2] + "/assets/*.js"):
    text = open(path, encoding="utf8").read()
    if "no thumbnail of the document" not in text:
        continue
    for old, new in [
        ("saved(a,l){e.get(a)!==l&&(", 'saved(a,l){console.log("PROBE saved "+a.slice(-6)+" rev "+l+" taken "+e.get(a)+" running "+(r&&r.id.slice(-6)+"@"+r.revision));e.get(a)!==l&&('),
        ("cancel(){n=null,", 'cancel(){console.log("PROBE cancel pending "+(n&&n.id.slice(-6))+" running "+(r&&r.id.slice(-6)));n=null,'),
        ("try{const c=await t.picture(a.id,l.signal,a.revision);", 'try{console.log("PROBE run "+a.id.slice(-6)+"@"+a.revision+" try "+a.attempt);const c=await t.picture(a.id,l.signal,a.revision);console.log("PROBE picture "+(c===null?"null":c==="later"?"later":c.length)+" aborted "+l.signal.aborted);'),
        ("d!==null&&await t.keep(a.id,d)!==!1&&e.set(a.id,a.revision)}catch(c){", 'd!==null&&await t.keep(a.id,d).then(k=>(console.log("PROBE kept "+k),k))!==!1&&e.set(a.id,a.revision)}catch(c){console.log("PROBE threw "+c.message+" aborted "+l.signal.aborted);'),
        ("if(h?.id!==c||f.activeId!==c||f.failure)return null;", 'if(h?.id!==c||f.activeId!==c||f.failure)return console.log("PROBE null:not-shown "+(h?.id===c)+" "+(f.activeId===c)+" "+!!f.failure),null;'),
        ("if(d.aborted||p===null||p.head.revision!==u||n!==h)return null;", 'if(d.aborted||p===null||p.head.revision!==u||n!==h)return console.log("PROBE null:head "+d.aborted+" "+(p&&p.head.revision)+" "+u+" "+(n===h)),null;'),
        ("return d.aborted||n!==h||y.activeId!==c||y.failure||y.unsaved||!g()?null:", 'console.log("PROBE drawn "+(b&&b.length)+" exported "+(w&&w.length)+" after "+d.aborted+" "+(n===h)+" "+(y.activeId===c)+" unsaved "+y.unsaved+" current "+g());return d.aborted||n!==h||y.activeId!==c||y.failure||y.unsaved||!g()?null:'),
        ("function o(s,a){const l=", 'function o(s,a){console.log("PROBE track "+s.slice(-6)+" "+!!a);const l='),
    ]:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    old = 'let ot=wt.read(dt,ve);if(ot===null&&(await t.localSourceRefreshRef.current(ve,at),ot=wt.read(dt,ve)),ot===null)'
    new = 'let ot=wt.read(dt,ve);const o0=t.localSourceOwnerRef.current;console.log("PROBE capture first "+(ot!==null)+" owner "+(o0===dt?"same":o0?"other":"none")+" active "+dt.active+" bound "+wt.isBound(dt,ve));if(ot===null&&(await t.localSourceRefreshRef.current(ve,at),ot=wt.read(dt,ve),setTimeout(async()=>{console.log("PROBE capture later "+(wt.read(dt,ve)!==null));const ob=wt.begin(dt,ve);console.log("PROBE begin "+(ob!==null));try{const st=await ve.readLocalInteraction(at);console.log("PROBE direct "+JSON.stringify(st,(k,v)=>typeof v=="bigint"?String(v):v).slice(0,200));if(ob)console.log("PROBE published "+wt.publish(ob,st))}catch(err){console.log("PROBE direct threw "+err.message)}},600)),ot===null)'
    assert old in text, "capture"
    text = text.replace(old, new)
    for old, new in [
        ('if(this.query)return Promise.reject(new Error("local-interaction.busy"));', 'if(this.query){const q=this.query;console.log("PROBE q busy inst "+this.instanceId+" req "+q.requestId+" token "+!!q.token+" cancelled "+q.cancelled+" consuming "+q.consuming+" terminal "+q.terminalConsumed+" next "+q.nextOrdinal+" age "+Math.round(performance.now()-q.at));return Promise.reject(new Error("local-interaction.busy"))}'),
        ('this.query={requestId:i,', 'console.log("PROBE q read inst "+this.instanceId+" req "+i+" seq "+r.sequence);this.query={at:performance.now(),requestId:i,'),
        ('receive(e){const n=this.query;if(!n)return;', 'receive(e){const n=this.query;console.log("PROBE q recv "+e.kind+" inst "+this.instanceId+" q "+(n&&n.requestId)+" "+(e.requestId??e.token?.requestId??e.page?.requestId)+" "+(e.code??"")+" cancelled="+e.cancelled+" ord="+e.token?.ordinal+" have="+n?.token?.ordinal+" term="+n?.terminalConsumed);if(!n)return;'),
        ('finish(e=null){const n=this.query;if(!n)return;', 'finish(e=null){const n=this.query;console.log("PROBE q finish inst "+this.instanceId+" "+(n&&n.requestId)+" "+(n?.failure?.message??e?.message??"ok"));if(!n)return;'),
    ]:
        assert text.count(old) == 1, old
        text = text.replace(old, new)
    open(path, "w", encoding="utf8").write(text)
