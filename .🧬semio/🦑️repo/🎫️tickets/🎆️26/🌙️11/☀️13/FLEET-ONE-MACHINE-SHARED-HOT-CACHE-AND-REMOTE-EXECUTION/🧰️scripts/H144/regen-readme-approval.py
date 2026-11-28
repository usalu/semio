"""H144: recomputes the pinned preimage of 🧪️test/README.md in the current-source approval, the taxonomy and its snapshot fixture. usage: regen-readme-approval.py <root of the tree to edit (checkout or stage tree)> [readme root]"""
import hashlib,re,sys
root=sys.argv[1].rstrip('/')+'/';readme_root=(sys.argv[2] if len(sys.argv)>2 else root).rstrip('/')+'/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
readme=open(readme_root+'🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/README.md','rb').read()
nh,ns=hashlib.sha256(readme).hexdigest(),len(readme)
a=root+L+'🖼️assets/🪪️current-source-approval/🔣️.json';s=open(a,encoding='utf8').read()
old_h=re.search(r'"currentPreimage": \{\s*"sha256": "([0-9a-f]{64})",\s*"size": (\d+)',s);oh,os_=old_h.group(1),old_h.group(2)
oa=hashlib.sha256(s.encode()).hexdigest()
s=s.replace(oh,nh).replace(f'"size": {os_}',f'"size": {ns}');open(a,'w',encoding='utf8').write(s)
na=hashlib.sha256(s.encode()).hexdigest()
for q in ['🔣️taxonomy.json','🧪️tests/🧫️fixtures/🌳️transaction-taxonomy-snapshot/🔣️.json']:
    p=root+L+q;t=open(p,encoding='utf8').read();t=t.replace(oh,nh).replace(f'"size": {os_}',f'"size": {ns}').replace(oa,na);open(p,'w',encoding='utf8').write(t)
print(nh,ns,na)
