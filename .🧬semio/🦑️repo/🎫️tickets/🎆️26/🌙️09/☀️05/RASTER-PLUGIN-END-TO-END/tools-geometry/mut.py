import re,os,collections
for r in ('/private/tmp/l2','/private/tmp/l1','/Users/ueli/Documents/semio'):
    k=[];sv=[]
    for d,_,fs in os.walk(r+'/✏️s/🔌️plugins/🖨️raster'):
        if '🧪' in d: continue
        for f in fs:
            if f.endswith('.rs'):
                c=open(os.path.join(d,f),encoding='utf-8').read()
                k+=re.findall(r'SemanticDescriptor\s*\{\s*verb:\s*"[^"]*",\s*entity:\s*"[^"]*",\s*kind:\s*"([^"]+)"',c)
    print(r[-6:],len(k),'mutation kinds, dup',[a for a,n in collections.Counter(k).items() if n>1])
