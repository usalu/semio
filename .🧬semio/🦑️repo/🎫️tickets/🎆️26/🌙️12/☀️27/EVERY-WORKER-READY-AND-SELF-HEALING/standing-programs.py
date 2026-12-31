"""🧍️ How the number of our own programs on a machine developed, from the published history of one-minute samples: every step of three or more that lasted ten minutes, and the programs published by name with their start. Reads only the store. Usage: standing-programs.py <origin>..."""
import json,os,struct,sys,time
S='/Users/Shared/semio-store/v1/origins/';T=lambda ms:time.strftime('%d %H:%M',time.localtime(ms/1000))
def series(o,name,tier):
    b=open(f'{S}{o}/metrics/t{tier}.ring','rb').read();step,rows,n,_,size,start=struct.unpack_from('<6I',b,8);k=b[64:start].split(b'\0')[0].decode().split('\n')[:n].index(name);out=[]
    for r in range(rows):
        at=start+r*size;ms=struct.unpack_from('<Q',b,at)[0]
        if 1.7e12<ms<2e12:
            lo,hi,tot,last,c=struct.unpack_from('<4dI',b,at+12+k*36)
            if c:out.append((ms,lo,hi,last,tot/c))
    return sorted(out)
for o in sys.argv[1:]:
    print('=====',o);d=json.load(open(S+o+'/memory.json'));print({k:(v['count'],v['megabytes']) for k,v in d['subjects']['byKind'].items()})
    for x in d['subjects']['top']:print('  since',T(d['atMs']-x['elapsedSeconds']*1000),x['kind'],round(x['megabytes']),'MB',x['owner'][:44].replace('.🧬semio/🦑️repo/⚡️cache/implementation/',''))
    c=series(o,'warden.subjects.count',2);m={r[0]:r[4]/2**20 if r[4]>1e6 else r[4] for r in series(o,'warden.subjects.memory',2)};L=[r[1] for r in c];print('samples',len(c),T(c[0][0]),'to',T(c[-1][0]))
    floor=[min(L[max(0,i-9):i+1]) for i in range(len(L))];prev=None
    for i in range(10,len(c),1):
        a,b=min(L[max(0,i-20):i-10] or [L[0]]),min(L[i-9:i+1])
        if prev is None or abs(b-prev[0])>=3 and abs(b-a)>=3:
            print('  ',T(c[i-9][0]),'standing programs',int(b),'' if prev is None else f'({int(b-prev[0]):+d})',f'{m.get(c[i][0],0):.0f} MB');prev=(b,)
