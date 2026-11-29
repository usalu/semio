"""H205: builds proof/law (tables of the world live+s2+stage, staged project files, the staged termination test with its live siblings, the probe) for the worker. usage: make-law-proof.py <world-tree> <stage-tree>"""
import os,shutil,sys
R="/Users/ueli/Documents/semio";T=os.path.join(R,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H205")
world,stage=sys.argv[1:3];OUT=T+"/proof/"+(sys.argv[3] if len(sys.argv)>3 else "law")
P="🧰️framework/🔨️modules/🏃️process";L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
for name,rel in{"process":P+"/🧪️testing/🗂️suites/🔣️.json","caching":L+"/⚡️caching/🗂️suites/🔣️.json","build":L+"/🏗️build/🗂️suites/🔣️.json"}.items():shutil.copy(os.path.join(world,rel),OUT+"/"+name+".json")
shutil.copy(os.path.join(stage,P+"/📋️project.json"),OUT+"/process-project.json")
shutil.copy(os.path.join(stage,L+"/⚡️caching/📋️project.json"),OUT+"/caching-project.json")
shutil.copy(T+"/law-probe.ts",OUT+"/🟦️.ts")
for rel in["🧪️tests/🟦️.ts","🧪️tests/🪟️taskkill/🟦️.ts","🧪️tests/🛡️identity/🟦️.ts","🧹️reaper/🧪️tests/🟦️.ts","🧹️reaper/🪟️job/🧪️tests/🟦️.ts","🤝️shared-child/🧪️tests/🟦️.ts"]:
    full="🪓️termination/"+rel;src=os.path.join(stage,P,full)
    if not os.path.exists(src):src=os.path.join(R,P,full)
    dest=OUT+"/termination-root/"+full;os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(src,dest)
print(os.path.relpath(OUT+"/🟦️.ts",R))
