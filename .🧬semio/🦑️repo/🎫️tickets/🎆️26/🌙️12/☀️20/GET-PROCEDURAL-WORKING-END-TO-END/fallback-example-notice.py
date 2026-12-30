"""📣️ Patch 30's core as a shell-bundle edit, for a site whose shell is not rebuilt: the "Opening example …" notice leaves when the
opening settles or is cancelled (not its footer position and not the fault/unmount effects): `fallback-example-notice.py <site>`;
then `fallback-seal.py <site>`."""
import glob, re, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('case"SET_TRANSIENT_NOTICE":return ki(t,"transientNotice",e.value);', 'case"SET_TRANSIENT_NOTICE":return ki(t,"transientNotice",typeof e.value=="function"?e.value(t.transientNotice):e.value);')
swap('Ve!==""&&Re(afe("openingExample",m,{example:We}),"info",Be);const nt=',
     'const wx=()=>c({type:"SET_TRANSIENT_NOTICE",value:wn=>wn?.kind==="info"&&wn.code?.startsWith("example.")?null:wn});rt.signal.aborted||(Ve!==""&&Re(afe("openingExample",m,{example:We}),"info",Be),rt.signal.addEventListener("abort",wx,{once:!0}));const nt=')
swap('try{const lt=await pe(ehe(q.controllerId,Ve));return lt.kind==="refused"&&nt(lt.diagnostic===void 0?MNe(lt.reason,m):Ym(lt.diagnostic,q,g).text),lt}catch(lt){throw nt(lt instanceof Error?lt.message:String(lt)),lt}',
     'try{const lt=await pe(ehe(q.controllerId,Ve));return rt.signal.aborted||(lt.kind==="refused"?nt(lt.diagnostic===void 0?MNe(lt.reason,m):Ym(lt.diagnostic,q,g).text):wx()),lt}catch(lt){throw rt.signal.aborted||nt(lt instanceof Error?lt.message:String(lt)),lt}finally{rt.signal.removeEventListener("abort",wx)}')
open(shell, "w").write(text)
