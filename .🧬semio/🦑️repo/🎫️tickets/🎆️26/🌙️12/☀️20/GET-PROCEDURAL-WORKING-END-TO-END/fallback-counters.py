"""⏲️ Patch 43 as a shell-bundle edit, for a site whose shell is not rebuilt: the counters of a drawing page deadline leave as exact integers: `fallback-counters.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
text = open(shell).read()
old = "y=p&&(g?d5n(p):wZe(p,aI))"
new = 'y=p&&(c==="flowEvalResolve"&&typeof p.drawScene=="string"?((H,E)=>({...E(H,["nodeHash","from"]),...H.output&&typeof H.output=="object"&&!Array.isArray(H.output)&&{output:E(H.output,["drawDeadline","from"])}}))(p,(F,K)=>Object.fromEntries(Object.entries(F).map(([V,W])=>[V,K.includes(V)&&Number.isSafeInteger(W)&&W>=0?aI(BigInt(W)):W]))):g?d5n(p):wZe(p,aI))'
assert text.count(old) == 1, (old, text.count(old))
open(shell, "w").write(text.replace(old, new))
