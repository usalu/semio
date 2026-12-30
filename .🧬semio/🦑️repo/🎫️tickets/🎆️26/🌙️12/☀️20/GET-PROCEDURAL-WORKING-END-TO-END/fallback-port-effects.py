"""📤️ The document-port fix as a shell-bundle edit (on a site carrying patch 56): the port hands on the program's host effects its turn
carried: `fallback-port-effects.py <site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('N=L=>dp(C,`document-port#${g}`,B=>du(C,async()=>(E.assertActive(),Ig(C,await h(C,L,{activation:E}),"Interactive",new Set,z=>f(g,z),!0,E,B))),!1),',
     'N0=L=>dp(C,`document-port#${g}`,B=>du(C,async()=>(E.assertActive(),Ig(C,await h(C,L,{activation:E}),"Interactive",new Set,z=>f(g,z),!0,E,B))),!1),'
     'N=async L=>{const B=await N0(L),A=[],H=[];for(const U of B.effects){if(U.tag==="respond")continue;const W=U.tag==="send-message"?U.val:void 0;(cg(U,g)||W?.target?.tag==="backbone"?A:H).push(U)}'
     'if(H.length>0)try{r.publishBackgroundTurn(g,H,O.port,"job-completion",!1,E),r.flushReservedJobDrives()}catch(U){console.warn(`[os-shell] ${H.length} host effect(s) of document-port#${g} discarded`,U)}return{...B,effects:A}},')
open(shell, "w").write(text)
