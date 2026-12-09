import re,os,sys
root="/Users/ueli/Documents/semio"
cat=set(re.findall(r'^  "([^"]+)": `',open(root+"/🧰️framework/🔨️modules/🖼️assets/🔣️icons/🤖️generated/🖼️icons/🟦️.ts",encoding="utf8").read(),re.M))
alias=set(re.findall(r'^\s*"?([a-z0-9-]+)"?:\s*"[a-z0-9-]+",?$',re.search(r'CATALOG_ICON_ALIASES.*?\n};',open(root+"/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔣️Icons/🟦️.tsx",encoding="utf8").read(),re.S).group(0),re.M))
pat=re.compile(r'(?i)icon[A-Za-z_]*\s*(?:[:=]|\()\s*(?:[A-Za-z:_]+(?:::|\.)?(?:try_from_str|from_str|new|from)\()?\s*(?:Some\()?"([a-z0-9]+(?:-[a-z0-9]+)*)"')
base=sys.argv[1]
miss={}
for d,ds,fs in os.walk(base):
    ds[:]=[x for x in ds if x not in("node_modules","target",".git","🧪️tests")]
    for f in fs:
        if not f.endswith((".rs",".ts",".json",".semio",".tsx")) or f=="Cargo.lock": continue
        p=os.path.join(d,f)
        try:t=open(p,encoding="utf8").read()
        except:continue
        for m in pat.finditer(t):
            i=m.group(1)
            if i not in cat and i not in alias:
                ln=t.count("\n",0,m.start())+1
                miss.setdefault(i,[]).append(f"{os.path.relpath(p,base)}:{ln}")
for i,v in sorted(miss.items()): print(i,len(v),v[0][-70:],"|",t and "")
