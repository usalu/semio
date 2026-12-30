import os,subprocess,sys
base="/private/tmp/claude-501/s/220557786835/scratchpad"; live="/Users/ueli/Documents/semio"
out=live+"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/WAVE-3/speed"
def diff(rel,new):
    old=os.path.join(live,rel)
    a="/dev/null" if new else old
    r=subprocess.run(["diff","-u","--label","/dev/null" if new else "a/"+rel,"--label","b/"+rel,a,os.path.join(base,"copy",rel)],capture_output=True)
    assert r.returncode==1,(rel,r.returncode,r.stderr)
    return r.stdout
def patch(name,changed,added):
    os.makedirs(out,exist_ok=True)
    open(out+"/"+name,"wb").write(b"".join([diff(r,False) for r in changed]+[diff(r,True) for r in added]))
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"; C=E+"📐️Canvas2dHost/"; U="🧰️framework/🔨️modules/🖱️ui/"
canvas=([C+x for x in ["🗂️layers-session/🟦️.ts","🎨️paint/🟦️.ts","🔲️layer-extent/🟦️.ts","🔶️scene/🟦️.tsx","🟦️.tsx","🧪️tests/🖼️original-cap/🟦️.ts","🧪️tests/✂️layer-culling/🟦️.ts"]]+[U+"🌐️i18n/🧩️content-hosts/🟦️.ts",U+"🧱️elements/📚️I18n/🟦️.tsx",E+"🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🧪️tests/🖼️original-port/🟦️.tsx"],[C+"🧪️tests/🖼️original-cap/🔣️.json",C+"🧪️tests/🧫️fixtures/✂️layer-culling/🧮️pan-cost.json"])
P="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/"
patches={"1-canvas-host.patch":canvas}
if len(sys.argv)>1: exec(open(sys.argv[1]).read())
for name,(changed,added) in patches.items(): patch(name,changed,added); print(name,len(open(out+"/"+name,"rb").read()))
