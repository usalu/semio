"""🔗️ Names every file that a tracked TypeScript source opens through new URL("./…", import.meta.url) or spawns beside itself and that does not stand on live; such names are not imports, so loads-whole.py does not see them. Reads only. Usage, from the checkout root: python3 -I opened-by-url.py"""
import os,re,subprocess
r=subprocess.run(['git','-c','core.quotepath=off','grep','-nE',r'new URL\(\s*["`'+"'"+r']\.[^"`]*["`'+"'"+r']\s*,\s*import\.meta\.url','--','*.ts','*.tsx','*.mjs',':!.🧬semio'],capture_output=True,text=True).stdout.split('\n');n=0
for l in r:
    m=re.match(r'(.+?):(\d+):(.*)',l)
    if not m or not os.path.isfile(m[1]):continue
    for x in re.findall(r'''new URL\(\s*(["'])(\.[^"'$]*)\1\s*,\s*import\.meta\.url''',m[3]):
        n+=1;q=os.path.normpath(os.path.join(os.path.dirname(m[1]),x[1].split('?')[0]))
        if not os.path.exists(q):print('TEST' if '🧪️' in m[1] or '.test.' in m[1] else 'PRODUCT',q[-120:],'| by',m[1][-70:]+':'+m[2])
print(n,'names read')
