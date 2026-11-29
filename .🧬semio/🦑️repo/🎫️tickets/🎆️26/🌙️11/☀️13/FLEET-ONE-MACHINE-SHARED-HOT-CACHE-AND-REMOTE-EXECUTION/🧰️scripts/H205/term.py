import sys
sys.path.insert(0,".")
from stage import Stage
rel="🧰️framework/🔨️modules/🏃️process/🪓️termination/🧪️tests/🟦️.ts"
s=Stage();t=s.live(rel).decode("utf8")
for l in ['import "./🛡️identity/🟦️.ts";\n','import "../🧹️reaper/🧪️tests/🟦️.ts";\n','import "../🤝️shared-child/🧪️tests/🟦️.ts";\n']:
    assert l in t;t=t.replace(l,"")
s.put(rel,t);s.save()
