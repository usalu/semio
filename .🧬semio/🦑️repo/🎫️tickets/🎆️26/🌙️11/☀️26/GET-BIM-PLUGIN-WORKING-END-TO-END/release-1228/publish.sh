#!/bin/zsh
# publish.sh : finish the current dist beside the committed release into a clean copy, verify it, then copy it into the Pages checkout (no git write)
set -e
R=$HOME/Documents/bim.semio-tech.com; P=$HOME/.sbct/pub; rm -rf "$HOME/.sbct/pub"; mkdir -p "$P"
git -C "$R" archive HEAD | tar -x -C "$P"
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END"; BUN=$(ls -d ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
cd "$T"; "$BUN" --smol site/finish-1228.mjs ~/.frz/site-1228/src ~/.frz/site-1228/dist "$P" | tail -3 | cut -c1-260
python3 -I - "$P" <<'X'
import os,json,sys,re
p=sys.argv[1];r=json.load(open(p+'/release.json'));big=[];n=s=0
for a,d,f in os.walk(p):
    for x in f:
        z=os.path.getsize(a+'/'+x);n+=1;s+=z
        if z>=95_000_000: big.append(x)
assert not big,big
assert open(p+'/CNAME').read().strip()=='bim.semio-tech.com'
assert os.path.exists(p+'/.nojekyll')
h=open(p+'/index.html').read()
for t in r['trees']: assert os.path.isdir(p+t),t
for u in re.findall(r'(?:src|href)="(/[^"?#]+)"',h):
    from urllib.parse import unquote
    assert os.path.exists(p+unquote(u)),u
assert os.path.expanduser('~') not in h
print('verified',n,'files',round(s/1e6),'MB, trees',r['trees'])
X
rsync -a --delete --exclude .git "$P/" "$R/"
git -C "$R" status --short | cut -c1-100 | head -12; du -sh "$R" | cut -f1
