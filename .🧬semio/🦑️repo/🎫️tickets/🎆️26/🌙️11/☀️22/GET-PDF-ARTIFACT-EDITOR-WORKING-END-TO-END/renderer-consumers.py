"""🔎️ Lists importers of the world and node-graph host names of the renderer entry."""
import re,os,subprocess
R='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/'
s=open(R+'🌍️scene-and-world-hosts/🟦️.ts').read()
def region(n):
    a=s.index('//#region 🔖️'+n); b=s.index('//#endregion 🔖️'+n)
    body=re.search(r'export\s*\{(.*?)\}',s[a:b],re.S).group(1)
    return {re.sub(r'^type\s+','',x.strip()) for x in body.split(',') if x.strip()}
world=region('WorldTerrainLayerHost')|region('World3dHost')|{'IconRenderHost'}; graph=region('NodeGraphHost')
files=subprocess.run(['git','-c','core.quotepath=off','ls-files','-co','--exclude-standard','-z','--','*.ts','*.tsx'],capture_output=True,text=True).stdout.split('\0')
pat=re.compile(r'(?:import|export)(?:\s+type)?\s*\{([^{}]*)\}\s*from\s*["\']([^"\'\n]*)["\']|const\s*\{([^{}]*)\}\s*=\s*await\s+import\(["\']([^"\']*)["\']\)')
for f in files:
    if not f or f.startswith('.🧬semio') or not os.path.isfile(f): continue
    for m in pat.finditer(open(f,errors='ignore').read()):
        spec=m.group(2) or m.group(4)
        if not re.search(r'framework-os-renderer|framework-renderer-react|🧑‍🎨engine/🎯️targets/⚛️react/(📦️packages/🟦️typescript/)?🟦️\.tsx$',spec) and not (spec.endswith('/🟦️.tsx') and 'targets/⚛️react' in spec and 'ui/' not in spec): continue
        names=[x.strip() for x in (m.group(1) or m.group(3)).split(',') if x.strip()]
        w=[n for n in names if re.sub(r'^type\s+','',n).split(' as ')[0].split(':')[0].strip() in world]
        g=[n for n in names if re.sub(r'^type\s+','',n).split(' as ')[0].split(':')[0].strip() in graph]
        if w or g: print(f,'|',spec[-60:],'| W',w[:8],'| G',g[:8])
