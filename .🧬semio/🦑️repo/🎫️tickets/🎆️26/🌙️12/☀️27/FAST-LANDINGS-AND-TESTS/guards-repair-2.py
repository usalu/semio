"""🩹️ Lets a pure help call of a confined program start (`diskutil image attach --help`): help as the last word and no disk, image or absolute path named. Policy, schema, guard, Python oracle and cases together. Works once; exit 1 when a text differs."""
import os,sys
B=os.path.expanduser(sys.argv[1] if len(sys.argv)>1 else '~/.local/share/semio/test-guards-stage/tree/')+'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/';F=B+'🚧️fence/🧯️machine-commands/';T=B+'🧪️tests/🧯️machine-commands/'
edits=[(F+'🔣️.json',' "wrappers": [',' "helps": ["--help", "-help"],\n "wrappers": ['),
 (F+'🧬️schema/🔣️.json','"images", "wrappers"','"images", "helps", "wrappers"'),(F+'🧬️schema/🔣️.json','  "wrappers": {"$ref"','  "helps": {"$ref": "#/definitions/Words"},\n  "wrappers": {"$ref"'),
 (F+'🟨️.mjs',' return !operands.length||!operands.every(',' if(!operands.length)return !policy.helps.includes(words.at(-1).toLowerCase());\n return !operands.every('),
 (T+'🐍️.py','        return not operands or not all(map(own,operands))','        if not operands: return lower[-1] not in policy["helps"]\n        return not all(map(own,operands))'),
 (T+'🔣️.json','  {"argv": ["umount", "$TMP/mount"], "refused": false},','  {"argv": ["diskutil", "image", "attach", "--help"], "refused": false},\n  {"argv": ["hdiutil", "attach", "-help"], "refused": false},\n  {"argv": ["diskutil", "apfs", "deleteContainer", "disk8", "--help"], "refused": true},\n  {"argv": ["diskutil", "image", "attach"], "refused": true},\n  {"argv": ["umount", "$TMP/mount"], "refused": false},')]
new={}
for f,a,b in edits:
    t=new.get(f) or open(f,encoding='utf8').read()
    if t.count(a)!=1:sys.exit(print('text differs',f[-60:],a[:50]) or 1)
    new[f]=t.replace(a,b)
for f,t in new.items():open(f,'w',encoding='utf8').write(t)
print('repaired',len(new),'files')
