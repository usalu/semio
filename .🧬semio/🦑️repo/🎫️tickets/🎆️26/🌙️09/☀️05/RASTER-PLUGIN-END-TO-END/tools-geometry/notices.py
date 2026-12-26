import os,re,difflib,collections
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
F='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs'
os.chdir('/private/tmp/l2')
old=open(F,encoding='utf-8').read(); lines=old.splitlines(True)
drop={19:'raster.outline.settings-invalid',20:'raster.outline.nothing-to-stroke',174:'raster.merge.clipping-split',259:'raster.style.no-silhouette'}
drop={}
new=''.join(l for i,l in enumerate(lines,1) if i not in drop)
pass
pass
rows=re.findall(r'\(\s*"((?:\\.|[^"\\])*)",\s*LocalizedLabel::(\w+)\(\s*"((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"',new)
print('rows',len(rows),'LocalizedLabel',new.count('LocalizedLabel::'),collections.Counter(r[1] for r in rows))
print('dup',[c for c,n in collections.Counter(r[0] for r in rows).items() if n>1])
print('blank',[r[0] for r in rows if not r[2].strip() or not r[3].strip()])
ph=lambda t:sorted(re.findall(r'\{([^}]*)\}',t)) if t.count('{')==t.count('}') else None
print('placeholder',[r[0] for r in rows if ph(r[2]) is None or ph(r[2])!=ph(r[3])])
print('grammar-suspect',[r[0] for r in rows if not re.fullmatch(r'[a-z][a-z0-9]*([.-][a-z0-9]+)*',r[0])])
def seg(s): return all(p and all(c.islower() or c.isdigit() for c in p) and (i>0 or p[0].islower()) for i,p in enumerate(s.split('-')))
print('grammar',[r[0] for r in rows if not (len(r[0].split('.'))>=3 and all(seg(s) for s in r[0].split('.')))])
