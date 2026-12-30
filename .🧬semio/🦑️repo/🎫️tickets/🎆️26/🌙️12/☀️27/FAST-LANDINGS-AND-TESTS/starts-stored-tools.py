"""🧰️ Names the test files that may start `repo` inside their copy: there live's STORED tools run, not the stage's text, so their green says nothing about a stage that changes the tools. Usage: python3 -I starts-stored-tools.py <test file>… | --all. Exit 0 none, 1 at least one. By pattern; a start through a helper with another name is not seen."""
import os,re,sys
R='/Users/ueli/Documents/semio/';P=re.compile(r'''(?:spawn|spawnSync|execFile|execFileSync|Bun\.spawn(?:Sync)?)\w*\(\s*\[?\s*["'`](?:repo|[^"'`\n]*/repo)["'`]|SEMIO_REPO_BINARY|runSealedDoor''')
files=sys.argv[1:]
if files==['--all']:files=[os.path.relpath(d+'/'+f,R) for d,_,fs in os.walk(R+'🧰️framework/🛍️products/🦑️repo/🔨️modules') if '🧪️' in d and 'node_modules' not in d for f in fs if f.endswith(('.ts','.mjs'))]
hit=[(f,sorted({m.group(0)[:40] for m in P.finditer(open(os.path.join(R,f),encoding='utf8',errors='replace').read())})) for f in files if os.path.isfile(os.path.join(R,f))]
hit=[h for h in hit if h[1]]
for f,w in hit:print('MAY RUN THE STORED TOOLS',f,w)
print(len(files),'files looked at,',len(hit),'may start the stored tools');sys.exit(1 if hit else 0)
