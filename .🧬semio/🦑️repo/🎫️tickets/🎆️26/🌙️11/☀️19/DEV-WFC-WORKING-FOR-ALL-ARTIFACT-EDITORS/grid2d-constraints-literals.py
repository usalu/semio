import os,re,sys
for root,_,files in os.walk(sys.argv[1]):
    if 'node_modules' in root or 'target' in root: continue
    for f in files:
        if not f.endswith('.rs'): continue
        p=os.path.join(root,f); out=open(p).read(); pos=0; n=0
        for name,need in [('WfcTile2d','min_cells'),('Grid2dInferenceCommit','limit')]:
            pos=0
            while True:
                m=re.compile(name+r' \{').search(out,pos)
                if not m: break
                pos=m.end()
                before=out[max(0,m.start()-30):m.start()]
                if re.search(r'(struct|impl|for|->)\s*$',before): continue
                depth=1;i=m.end()
                while depth:
                    depth+= out[i]=='{'; depth-= out[i]=='}'; i+=1
                body=out[m.end():i-1]
                if re.search(r'(^|[,{]\s*)\.\.\w',body.strip()) or need in body or not re.search(r'\bid\b|assignments',body): continue
                stripped=body.rstrip(); tail=body[len(stripped):]
                add=(' ' if stripped.endswith(',') else ', ')+('..Default::default()')
                out=out[:m.end()]+stripped+add+(tail or ' ')+out[i-1:]; n+=1
        if n: open(p,'w').write(out); print(n,p)
