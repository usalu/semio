import json,sys
def convert(text):
    d=json.loads(text)
    rows=d['storage']['sourceBoundary']['unitLimits']
    lib={(r['manifest'],r['packageName'],r['target']) for r in rows if r['kind']=='library'}
    out=[]
    for r in rows:
        if r['kind']=='test':
            if (r['manifest'],r['packageName'],r['target']) in lib: continue
            r=dict(r,kind='library')
        out.append(r)
    d['storage']['sourceBoundary']['unitLimits']=out
    return json.dumps(d,indent=2,ensure_ascii=False)+"\n"
if __name__=='__main__':
    sys.stdout.write(convert(open(sys.argv[1],encoding='utf8').read()))
