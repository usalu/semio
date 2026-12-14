import json,sys,glob,os
R='/Users/ueli/Documents/semio'
def walk(x,y,p,depth,out):
    if isinstance(x,dict) and isinstance(y,dict):
        for k in sorted(set(x)|set(y)):
            if k not in x: out.append(('live+',p+'/'+k))
            elif k not in y: out.append(('lost+',p+'/'+k))
            elif depth>0: walk(x[k],y[k],p+'/'+k,depth-1,out)
            elif x[k]!=y[k]: out.append(('chg',p+'/'+k))
    elif x!=y: out.append(('chg',p))
def cmp(lostp,livep,depth=4):
    a=json.load(open(lostp)); b=json.load(open(livep)); o=[]; walk(a,b,'',depth,o); return o
if __name__=='__main__':
    for lp in sorted(glob.glob(R+'/.cache/f/lost/*/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/*/🔣️.json')):
        rel=lp.split('/lost/')[1].split('/',1)[1]
        o=cmp(lp,R+'/'+rel,int(sys.argv[1]) if len(sys.argv)>1 else 3)
        print(rel.split('catalog/')[1][:50],lp.split('/lost/')[1][:13],len(o),o[:6])
