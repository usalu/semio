import os,re
root="/Users/ueli/Documents/semio"
pat=re.compile(r"(RasterLayerNode::(?:Pixel|Group|Adjustment)|\bRaster(?:Snapshot|Artifact))\s*\{")
for base in ["✏️s","🧰️framework"]:
  for r,d,fs in os.walk(os.path.join(root,base)):
    d[:]=[x for x in d if x not in("node_modules","target","dist",".git")]
    for n in fs:
      if not n.endswith(".rs"): continue
      p=os.path.join(r,n)
      s=open(p,encoding="utf-8",errors="replace").read()
      if "Raster" not in s: continue
      for m in pat.finditer(s):
        i=m.end();depth=1;top=""
        while i<len(s) and depth:
          c=s[i]
          if c in "{([": depth+=1
          elif c in "})]": depth-=1
          if depth==1 and c not in "})]": top+=c
          i+=1
        if re.search(r"\.\.(?!\=)",top) : continue
        key="clipping" if m.group(1).startswith("RasterLayerNode") else "canvas"
        if re.search(r"\b"+key+r"\b",top): continue
        before=s[max(0,m.start()-40):m.start()]
        if re.search(r"(struct|impl|enum|for|->)\s*$",before): continue
        print(os.path.relpath(p,root).replace("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any","X").replace("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned","H"), s.count("\n",0,m.start())+1, s[m.start():min(i,m.start()+110)].replace("\n"," "))
