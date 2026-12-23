"""🪨️ Builds stage-overlaypin (lands directly after stage-landfix): the overlay holds `fixed.dir` as a physical file like `image.json`, so the storage anchors read it and no overlay write reaches the live record. Argument `test` leaves the policy as it is (red run)."""
import os,sys,json,shutil,hashlib
D=os.path.expanduser('~/.local/share/semio/cache-hits'); L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/'
POLICY=L+'🔣️.json'; TEST=L+'🧪️tests/🟦️.ts'; S=D+'/stage-overlaypin'; F=D+'/stage-landfix/tree/'
shutil.rmtree(S,ignore_errors=True); bases={}
for path in (POLICY,TEST):
    for side in ('tree','base'): os.makedirs(os.path.dirname(f'{S}/{side}/{path}'),exist_ok=True)
    sha=hashlib.sha256(open(F+path,'rb').read()).hexdigest(); bases[path]=sha
    shutil.copyfile(F+path,f'{S}/base/{sha}'); shutil.copyfile(F+path,f'{S}/tree/{path}'); os.remove(f'{S}/base/{path}') if os.path.exists(f'{S}/base/{path}') else None
def edit(path,old,new):
    t=open(f'{S}/tree/{path}').read(); assert t.count(old)==1,old[:60]; open(f'{S}/tree/{path}','w').write(t.replace(old,new))
if sys.argv[1:]!=['test']: edit(POLICY,'"materialized": ["image.json"]','"materialized": ["image.json", "fixed.dir"]')
edit(TEST,'test("the overlay mirror holds the receipt of a cache partition as a physical file and links the rest, because the reset observes the receipt without following links",','test("the overlay mirror holds the receipt and the backing record of a cache partition as physical single-link files and links the rest, because the storage laws observe both without following links and no overlay write may reach the live record",')
edit(TEST,'write(live,"b/l/fixed.dir","image");','write(live,"b/l/fixed.dir","record");write(live,"b/l/other.dir","image");')
edit(TEST,' expect(lstatSync(join(overlay,"b/l/fixed.dir")).isSymbolicLink()).toBe(true);\n',''' const observed=spawnSync("python3",["-I","-c","import os,stat,sys\\nfor name in sys.argv[1:]:\\n s=os.lstat(name); print(int(stat.S_ISREG(s.st_mode)),s.st_nlink)",join(overlay,"b/l/fixed.dir"),join(overlay,"b/l/image.json")],{encoding:"utf8"});
 expect(observed.stdout).toBe("1 1\\n1 1\\n");
 writeFileSync(join(overlay,"b/l/fixed.dir"),"overlay");
 expect(read(live,"b/l/fixed.dir")).toBe("record");
 expect(lstatSync(join(overlay,"b/l/other.dir")).isSymbolicLink()).toBe(true);
''')
json.dump({'version':1,'id':'stage-overlaypin','lane':'fleet-cache-hits','title':'overlay holds the partition backing record as a file','bases':bases,'deletes':[]},open(S+'/stage.json','w'),ensure_ascii=False,indent=1)
print('built')
