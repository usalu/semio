import sys,re,os
f=sys.argv[1]; name=os.path.splitext(os.path.basename(f))[0]
s=open(f,encoding='utf8').read()
m=re.search(r'#\[cfg\(test\)\]\s*\nmod tests\s*\{',s)
assert m
start=m.start(); body_start=m.end()
end=s.rstrip().rfind('}')
inner=s[body_start:end]
assert s[end+1:].strip()==''
d=os.path.join(os.path.dirname(f),'🧪️tests'); os.makedirs(d,exist_ok=True)
out=os.path.join(d,name+'.rs')
inner=inner.replace('"../../🧪️tests/','"../../../🧪️tests/')
open(out,'w',encoding='utf8').write(inner.strip('\n')+'\n')
s=s[:start]+'#[cfg(test)]\n#[path="🧪️tests/%s.rs"]\nmod tests;\n'%name
open(f,'w',encoding='utf8').write(s)
print(f,'->',out)
