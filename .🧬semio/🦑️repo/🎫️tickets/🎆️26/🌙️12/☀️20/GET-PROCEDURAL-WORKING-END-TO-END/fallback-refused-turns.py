"""🛟️ Patch 56 as a bundle edit, for a site whose shell is not rebuilt: a refused operation keeps the host effects its turns carried and
every host call routes them through one actor sink; a tool run start refused because the run is already live is no notice.
`fallback-refused-turns.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('async function dp(t,e,n,r=!0){const s=fxn(t),o=s.open(`${t}:${e}`,r);try{const a=await n(o);if(!s.isLive(o))throw Error(`typed-operation owner cancelled: ${o.label}`);const l=o.takeFault();if(l!==null)throw Pw(l);return a}finally{o.close()}}',
     'const rtK=new WeakMap;function rtKeep(e,n){return n.length>0&&rtK.set(e,[...n,...rtK.get(e)??[]]),e}'
     'async function dp(t,e,n,r=!0){const s=fxn(t),o=s.open(`${t}:${e}`,r);try{const a=await n(o);if(!s.isLive(o))throw Error(`typed-operation owner cancelled: ${o.label}`);const l=o.takeFault();if(l!==null)throw rtKeep(Pw(l),a?.effects??[]);return a}'
     'catch(a){const l=s.routeRefused?rtK.get(a):void 0;if(l){rtK.delete(a);try{s.routeRefused(l)}catch(c){console.error("refused-turn effects were not routed",c)}}throw a}finally{o.close()}}')
swap('let r=!1,s;for(const o of t){if(o.tag===g5)', 'let r=!1,s,rtF;for(const o of t){if(o.tag===g5)')
swap('if(!e||e.fault(a.token,l))throw Pw(l);continue}', 'if(!e)throw Pw(l);e.fault(a.token,l)&&(rtF??=Pw(l));continue}')
swap('n.push(l.effect)}}return s!==void 0?', 'n.push(l.effect)}}if(rtF)throw rtKeep(rtF,n);return s!==void 0?')
swap('l=await Ig(t,a,"Interactive",new Set,c=>c===a?n:r?.(c)??[],!1,s,o);',
     'l=await Ig(t,a,"Interactive",new Set,c=>c===a?n:r?.(c)??[],!1,s,o).catch(c=>{if(!MVe(c))throw c;const d=rtK.get(c)??[];rtK.delete(c);throw rtKeep(c,[...e.flatMap(f=>f.effects).filter(f=>!EVe(f)),...d])});')
swap('await dp(Y,`open#${G}`,',
     'fxn(Y).routeRefused=kept=>{const port=x.get(G)?.port.acquireTurn();try{o.publishBackgroundTurn(G,kept.filter(effect=>effect.tag!=="respond"),port??void 0,"job-completion",!1,Z)}finally{port?.release()}},await dp(Y,`open#${G}`,')
swap('P!==null&&rA(d)&&p.showTransientNotice(P.text,P.kind,P.code);', 'P!==null&&!(o.action==="toolRunStart"&&P.code==="toolRun.busy")&&rA(d)&&p.showTransientNotice(P.text,P.kind,P.code);')
swap('else if(Q!==null)rA(I.provenance.origin)&&', 'else if(Q!==null)!(y.action==="toolRunStart"&&Q.code==="toolRun.busy")&&rA(I.provenance.origin)&&')
open(shell, "w").write(text)
