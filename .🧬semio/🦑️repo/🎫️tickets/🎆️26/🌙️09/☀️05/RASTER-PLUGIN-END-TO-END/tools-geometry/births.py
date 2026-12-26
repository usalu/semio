import re,sys,pathlib
for path,name in ((sys.argv[1],None),(sys.argv[2],None)):
    s=pathlib.Path(path).read_text(encoding='utf-8')
    written=set(re.findall(r'\(\*target\)\.([a-z_0-9]+)',s))
    for m in re.finditer(r'\bstruct (\w+)[^\{;\n]*\{',s):
        i=m.end(); depth=1; j=i
        while depth: depth+={'{':1,'}':-1}.get(s[j],0); j+=1
        fields=re.findall(r'(?:^|[,{\n])\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([a-z]+\))? )?([a-z_0-9]+)\s*:(?!:)',s[i:j-1])
        if written&set(fields) and len(fields)>8: print(path.split('/')[-2],m.group(1),len(fields),"never written:",[f for f in fields if f not in written])
