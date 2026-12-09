import re,json,glob,sys,os
d=os.getcwd()
rows={}
for f in glob.glob(d+'/*/🦀️.rs'):
    s=open(f).read()
    for m in re.finditer(r'pub\(super\) const (\w+): SchemaMetadata = SchemaMetadata \{\s*name: "([^"]+)",\s*version: (\d+),\s*typescript: r####"(.*?)"####,\s*\};',s,re.S):
        rows[m.group(1)]=(m.group(2),int(m.group(3)),m.group(4))
lib=open(d+'/🦀️.rs').read()
order=re.findall(r'^    ([A-Z_0-9]+),$',lib.split('pub const TYPES')[1].split('];')[0],re.M)
assert len(order)==92 and all(o in rows for o in order),(len(order),len(rows))
header=re.search(r'String::from\("(.*?)"\)',lib).group(1).replace('\\n','\n')
os.makedirs(d+'/🧬️schema',exist_ok=True)
out=['{','  "version": 1,','  "header": '+json.dumps(header,ensure_ascii=False)+',','  "types": [']
out+=[ '    '+json.dumps({"name":rows[o][0],"version":rows[o][1],"typescript":rows[o][2]},ensure_ascii=False)+(',' if i<91 else '') for i,o in enumerate(order)]
out+=['  ]','}','']
open(d+'/🧬️schema/🔣️.json','w').write('\n'.join(out))
