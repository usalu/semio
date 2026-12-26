import re,collections,glob,os
R='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster'
S=R+'/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
a=open(S+'/🔌️app-assembly/🦀️.rs',encoding='utf-8').read()
names=re.findall(r'"(\w+)" as "[\w\-]+" =>',open(S+'/🎮️commands/🦀️.rs',encoding='utf-8').read())
decl=[]
decl+=[('explicit',i) for i in re.findall(r'\.(?:\w+_command|command)\(\s*(?:raster_\w+\(\s*)?"(\w+)"',a) ]
decl+=[('catalog',i) for i in re.findall(r'bounded_catalog\(\s*"(\w+)"',a)]
tables={}
for d,_,fs in os.walk(R):
    for f in fs:
        if f.endswith('.rs') and '🧪' not in d:
            c=open(os.path.join(d,f),encoding='utf-8').read()
            for m in re.finditer(r'pub (?:const|static) (RASTER_\w*COMMANDS|EXPORT_FORMAT_COMMANDS)\b[^=]*=\s*&?\[(.*?)\n\];',c,re.S):
                tables[m.group(1)]=re.findall(r'(?m)^\s*\(\s*"(\w+)"',m.group(2))
for n,v in tables.items():
    used=n in a; print(n,len(v),'used' if used else 'NOT in assembly')
    if used: decl+=[(n,i) for i in v]
print('other folds/loops:',re.findall(r'for \w[^\n]*in [^\n]{0,80}|(\w+_COMMANDS)\.iter',a)[:20])
c=collections.Counter(i for _,i in decl)
print('declared',len(decl),'unique',len(c),'commands',len(names))
print('dup',{i:[s for s,j in decl if j==i] for i,n in c.items() if n>1})
print('not declared',sorted(set(names)-set(c)))
print('declared but no command',sorted(set(c)-set(names)))
for meth in ('action_describe','action_interactive_job','command_args','keybinding','action_args','panel_tab','window_kind','utility','tool','mode','dialog','catalogue'):
    got=collections.Counter(re.findall(r'\.'+meth+r'\(\s*"([^"]+)"',a)); d={k:v for k,v in got.items() if v>1}
    if d: print('repeated',meth,d)
k=collections.Counter(re.findall(r'\.keybinding\(\s*"([^"]+)"',a)); print('keybinding literals',len(k))

declared=set(c)
ex=collections.Counter(re.findall(r'\.action_interactive_job\(\s*"(\w+)"',a))
loop=set(i for n,v in tables.items() if n in a for i in v)
print('classified twice',[k for k,v in ex.items() if v>1],'| explicit and in a loop',sorted(set(ex)&loop),'| command never classified',sorted(set(names)-set(ex)-loop),'| classified unknown',sorted(set(ex)-set(names)))
keys=re.findall(r'\.keybinding\(\s*"([^"]+)",\s*"(\w+)"',a)
print('chord bound twice',{k:[b for a_,b in keys if a_==k] for k,n in collections.Counter(a_ for a_,_ in keys).items() if n>1},'| key to unknown',sorted(b for _,b in keys if b not in names))
