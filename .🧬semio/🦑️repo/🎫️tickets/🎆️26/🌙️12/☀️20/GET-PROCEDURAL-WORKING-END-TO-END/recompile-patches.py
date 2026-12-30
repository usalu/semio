"""🩹️ Writes the patches of the recompile change (HEAD to the working tree, one per area) into recompile-patches and proves they rebuild the current files. Apply one with: patch -p1 -d <repository> -i <patch>"""
import json,os,subprocess,tempfile,shutil
root=subprocess.run(['git','rev-parse','--show-toplevel'],capture_output=True,text=True,check=True).stdout.strip(); os.chdir(root)
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END'
out=T+'/recompile-patches'; os.makedirs(out,exist_ok=True)
F=[
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🧪️tests/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🐍️.py",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🧫️macro/🦀️.rs",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🧫️caller/🦀️.rs",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🧪️tests/🔭️observed-resources/🧫️caller/resource.txt",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🐍️.py",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🤲️planned-hold/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🤲️planned-hold/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🤲️planned-hold/🐍️.py",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🛤️lane/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/lane-reuse.test.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/stage-headroom.test.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/warm-batch-credit.test.ts",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/lane-reuse.json",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/stage-headroom.json",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🐍️oracle/🧩️lane-reuse.py",
"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🧪️tests/🐍️oracle/🪜️stage-headroom.py",
"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🔎️verification/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/observation-rows.test.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🔣️observation-rows.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🐍️observation-rows.py",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🦀️.rs",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/policy.rs",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/🧪️tests/🦀️.rs",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🟦️.ts",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🧫️cases.json",
"🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🐍️oracle.py",
"🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/📤️promotion/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/settle-release.test.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🔁️promoter/🎟️capacity/🧪️tests/settle-release.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧬️schema/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts",
"📜️script.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🎻️orchestrator/🟦️.ts",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🎻️orchestrator/🔣️.json",
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🛰️resident-servers/🧪️tests/🎻️orchestrator/🐍️.py"
]
def area(p):
    for key,name in (('unit-cache','1-unit-cache'),('🔒️enforcement','1-unit-cache'),('component-pass','2-component-pass'),('driver-stages','2-component-pass'),('🔍️discovery','3-discovery'),('🏛️sealed','5-sealed-promoter')):
        if key in p: return name
    return '4-host-capacity'
def base(p):
    r=subprocess.run(['git','show','HEAD:'+p],capture_output=True)
    return r.stdout if r.returncode==0 else None
text={}
for p in F:
    old=base(p); new=open(p,'rb').read()
    if old==new: print('UNCHANGED vs HEAD',p); continue
    with tempfile.NamedTemporaryFile(delete=False) as h: h.write(old or b'')
    r=subprocess.run(['diff','-u','--label','a/'+p if old is not None else '/dev/null','--label','b/'+p,h.name,p],capture_output=True)
    assert r.returncode==1,(p,r.stderr); os.unlink(h.name)
    text[area(p)]=text.get(area(p),b'')+r.stdout
for name,body in sorted(text.items()): open(f'{out}/{name}.patch','wb').write(body); print(name,len(body))
check=tempfile.mkdtemp()
for p in F:
    old=base(p)
    if old is not None:
        os.makedirs(os.path.dirname(os.path.join(check,p)),exist_ok=True); open(os.path.join(check,p),'wb').write(old)
for name in sorted(text):
    r=subprocess.run(['patch','-p1','--quiet','-d',check,'-i',os.path.abspath(f'{out}/{name}.patch')],capture_output=True,text=True)
    if r.returncode: print(name,r.stdout[-500:],r.stderr[-500:])
bad=[p for p in F if not os.path.exists(os.path.join(check,p)) or open(os.path.join(check,p),'rb').read()!=open(p,'rb').read()]
print('round trip mismatches',len(bad),bad[:5]); shutil.rmtree(check)
