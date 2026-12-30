"""⏱️ Patch 55 as a bundle edit, for a site whose flow engine is not rebuilt: the flow pump waits (1, 2, 4 … 16 ms) after eight rounds that
produced nothing, polls through up to 512 silent steps (2 ms) in one turn and is woken by the page at once. It also names the pending requests to a measurement:
`[...globalThis.__semioFlowPumps].map((read) => read())`. `fallback-pump.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = [path for path in glob.glob(f"{sys.argv[1]}/assets/*.js") if "n.pumping=!0" in open(path).read()]
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('E=()=>{if(n.pumping)return;n.pumping=!0;const i=()=>{try{',
     'Z9={i:0,w:void 0,p:(globalThis.__semioFlowPumps??=new Set).add(()=>({rounds:Z9.i,pumping:n.pumping,blocked:!!n.blocked,pending:[...n.pending].map(([a,b])=>({request:String(a),operation:Object.keys(v).find(c=>v[c]===b.requestedOperation),cancelRequested:!!b.cancelRequested}))}))},'
     'Z8=f=>{if(Z9.i<=8)return r(f);const t=setTimeout(()=>{Z9.w=void 0,f()},Math.min(16,2**(Z9.i-9)));Z9.w=()=>{Z9.w=void 0,clearTimeout(t),r(f)}},'
     'E=()=>{Z9.i=0;if(n.pumping){Z9.w?.();return}n.pumping=!0;const i=()=>{let K0=!1;try{')
swap('u.closing&&!u.controlSent&&F(Fe(u.handle),()=>{u.controlSent=!0});', 'u.closing&&!u.controlSent&&F(Fe(u.handle),()=>{u.controlSent=!0})&&(K0=!0);')
swap('f.cancelRequested&&!f.cancelSent&&F(Se(u,n.generation),()=>{f.cancelSent=!0});', 'f.cancelRequested&&!f.cancelSent&&F(Se(u,n.generation),()=>{f.cancelSent=!0})&&(K0=!0);')
swap('n.blocked=void 0;continue}const f=g();if(f.length<0)throw new Error("Flow bridge closed");if(f.length===0)break;const d=K(f.bytes);',
     'n.blocked=void 0;K0=!0;continue}const f=g();if(f.length<0)throw new Error("Flow bridge closed");if(f.length===0){if(Object.values(n.retainedProgress).some(x=>x>0)){K0=!0;continue}if(!n.pending.size||++K1>=512||o()>=K2)break;u-=1;continue}K0=!0;const d=K(f.bytes);')
swap('const i=()=>{let K0=!1;try{', 'const i=()=>{let K0=!1,K1=0;const K2=o()+2;try{')
swap('[...n.sessions.values()].some(u=>u.closing))?r(i):n.pumping=!1}};r(i)}', '[...n.sessions.values()].some(u=>u.closing))?(Z9.i=K0?0:Z9.i+1,Z8(i)):n.pumping=!1}};r(i)}')
open(shell, "w").write(text)
