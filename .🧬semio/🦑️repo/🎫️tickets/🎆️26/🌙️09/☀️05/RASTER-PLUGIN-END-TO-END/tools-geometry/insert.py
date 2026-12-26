import os,re
root="/Users/ueli/Documents/semio"
pat=re.compile(r"(RasterLayerNode::(?:Pixel|Group|Adjustment)|\bRaster(?:Snapshot|Artifact))\s*\{")
skip_snapshot=["🧬️snapshot-clone/🦀️.rs","🏛️vector-and-gif-bridge/🦀️.rs","🧩️composite-and-media/🦀️.rs","🧪️testing/🦀️.rs","📝️text/📸️snapshot/🦀️.rs","📸️snapshot/📦️record/🦀️.rs","🪄️paged-transform/🦀️.rs","🪶️sqlite/📸️snapshot/🦀️.rs","✳️any/🧬️schema/🦀️.rs","🧬️schema/📸️snapshot/🦀️.rs"]
skip_all=["🧬️snapshot-clone/🦀️.rs","🌳️layer-tree-helpers/🦀️.rs","📤️ungroup-layer/🦀️.rs"]
total=0;files=0
for base in ["✏️s/🔌️plugins/🖨️raster"]:
  for r,d,fs in os.walk(os.path.join(root,base)):
    d[:]=[x for x in d if x not in("node_modules","target","dist")]
    for n in fs:
      if not n.endswith(".rs"): continue
      p=os.path.join(r,n)
      s=open(p,encoding="utf-8").read()
      if "Raster" not in s or any(p.endswith(k) for k in skip_all): continue
      inserts=[]
      for m in pat.finditer(s):
        i=m.end();depth=1;segs=[];start=i;top=""
        while i<len(s) and depth:
          c=s[i]
          if c in "{([": depth+=1
          elif c in "})]": depth-=1
          if depth==1 and c not in "})]": top+=c
          if depth==1 and c==",": segs.append((start,i));start=i+1
          if depth==0: segs.append((start,i))
          i+=1
        if ".." in re.sub(r"\.\.=","",top): continue
        if re.search(r"(struct|impl|enum|for|->)\s*$",s[max(0,m.start()-40):m.start()]): continue
        snap=not m.group(1).startswith("RasterLayerNode")
        if snap and any(p.endswith(k) for k in skip_snapshot): continue
        key="title" if snap else "locked"
        for a,b in segs:
          text=s[a:b]
          mm=re.match(r"(\s*)"+key+r"\b\s*(:\s*(.*?))?(\s*)$",text,re.S)
          if not mm: continue
          lead,val=mm.group(1),mm.group(3)
          spaced=": " in (mm.group(2) or "") 
          newline="\n" in lead
          sep=("," + lead) if newline else (", " if lead.startswith(" ") else ",")
          colon=": " if spaced or newline else ":"
          if snap:
            if "canvas" in top: break
            add=sep+"canvas"+colon+"Default::default()"+sep+"guides"+colon+"Vec::new()"
          else:
            if "clipping" in top: break
            if val is None: add=sep+"clipping"
            elif val.startswith("row."): add=sep+"clipping"+colon+"row.clipping"
            elif val.startswith("*"): add=sep+"clipping"+colon+"*clipping"
            else: add=sep+"clipping"+colon+"false"
          at=a+len(text.rstrip())
          inserts.append((at,add));break
        else:
          print("NOFIELD",p[len(root):],s.count("\n",0,m.start())+1)
      if inserts:
        for at,add in sorted(inserts,reverse=True): s=s[:at]+add+s[at:]
        open(p,"w",encoding="utf-8").write(s);total+=len(inserts);files+=1
print(total,files)
