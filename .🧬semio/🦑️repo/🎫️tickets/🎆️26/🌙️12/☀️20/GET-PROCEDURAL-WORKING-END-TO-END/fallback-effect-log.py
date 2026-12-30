"""🧾️ Measurement only, no change in behaviour: every host effect gets a serial number when first seen and one line per station goes into
a ring buffer, `globalThis.__fx.ring` (`{t, station, extra, effects: ["<serial>:<what>"]}`): `fallback-effect-log.py <site with 56>`;
then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


LOG = ('globalThis.__fx??=((ring,ids)=>{let n=0;const id=e=>{let i=ids.get(e);return i||ids.set(e,i=++n),i},'
       'what=e=>{const v=e.val??e.dispatchAction??e.invokeExtension??{};return[e.tag??Object.keys(e)[0],v.action??v.extensionId,v.req===void 0?"":"req="+v.req,v.args?.windowId??""].join(" ").trim()},'
       'f=(station,effects,extra)=>{const kept=effects&&effects.filter(e=>e&&typeof e=="object"&&e.tag!=="send-message");if(effects&&!kept.length)return;ring.push({t:Math.round(performance.now()),station,extra,effects:kept&&kept.map(e=>id(e)+":"+what(e))}),ring.length>4000&&ring.shift()};'
       'return f.ring=ring,f.same=(from,to)=>(to&&typeof to=="object"&&ids.set(to,id(from)),to),f.map=name=>{const m=new Map,set=m.set.bind(m),del=m.delete.bind(m);'
       'return m.set=(k,v)=>(f("parked:"+name,v,"instance "+k),set(k,v)),m.delete=k=>(f("taken:"+name,m.get(k),"instance "+k),del(k)),m},f})([],new WeakMap);')
swap("const rtP=new WeakSet;", LOG + "const rtP=new WeakSet;")
swap('const bh=new Map,n2=new Map;', 'const bh=__fx.map("until-command-reply"),n2=__fx.map("until-operation-completion");')
swap("hold(e){for(const n of e)", 'hold(e){__fx("arrived-held",[...e],this.label);for(const n of e)')
swap("for(const s of n)rtP.add(s);", 'for(const s of n)rtP.add(s);__fx("released-to-sink",n,o);')
swap("he.filter(pe=>{rtP.add(pe);", 'he.filter(pe=>{rtP.add(pe),__fx("routed",[pe],ue+" instance "+ae);')
swap("function e2(t){t=HG(t);", "function e2(t){return __fx.same(t,e20(t))}function e20(t){t=HG(t);")
swap("publish(r,s){if(s.length===0)return;", 'publish(r,s){if(s.length===0)return;__fx("unsolicited-publish",s,"instance "+r);')
swap("if(o(s))return}catch(a){", 'if(o(s))return void __fx("unsolicited-taken",s)}catch(a){')
swap("r.pending.unshift(...s)", '__fx("unsolicited-waiting",s),r.pending.unshift(...s)')
swap("const vt=mt.presentation;", 'const vt=mt.presentation;__fx("shell-pass",ze,"inputSeq "+mt.inputSeq+" current "+ie(mt));')
swap('if("dispatchAction"in pt){bXe(', 'if("dispatchAction"in pt){__fx("shell-dispatch-effect",[pt],"current "+ie(mt));bXe(')
swap("fDn(c,u,d,async(g,y)=>{if(!f())return;", '__fx("scheduled",[s],"delay "+d);fDn(c,u,d,async(g,y)=>{if(!f())return void __fx("drop:owner-not-current-at-timer",[s]);__fx("dispatch-start",[s]);')
swap('console.error(`scheduled dispatch of "${t}" failed`,a)', 'console.error(`scheduled dispatch of "${t}" failed`,a),__fx("drop:dispatch-failed",void 0,t+" "+a)')
open(shell, "w").write(text)
