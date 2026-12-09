import pickle,sys,json,base64,os,subprocess,datetime
exec(open('sim3.py').read().split("out=[]")[0])
def series(p):
    s=[]
    for rev,t in(('HEAD~1',T(2026,12,6,3,39)),('HEAD',T(2026,12,7,12,53))):
        g=git(rev,p)
        if g is not None: s.append((t,rev,g))
    for t,d in obs:
        e=snap[d].get(p)
        if e and 'base64' in e: s.append((t,d[:6],base64.b64decode(e['base64'])))
    s.append((9e99,'live',open(REPO+p,'rb').read()))
    return sorted(s,key=lambda x:x[0])
if __name__=='__main__':
    p=sys.argv[1];needle=sys.argv[2]
    for t,n,b in series(p):
        print(FM(t) if t<9e98 else 'live',n,needle in b.decode('utf8','replace'))
