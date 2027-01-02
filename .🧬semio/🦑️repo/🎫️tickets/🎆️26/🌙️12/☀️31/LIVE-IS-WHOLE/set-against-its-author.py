"""🪞️ Right before a landing: compares every file of a stage with what its author's Mac has now, and says when that Mac last wrote in the folders of the stage. Newer and quiet texts have to go in first. Asks one Mac, reads only. Usage, from the checkout root: python3 -I set-against-its-author.py <stage without -stage> <mac>"""
import os,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
n,m=sys.argv[1:3];T=os.path.expanduser('~/.local/share/semio/')+n+'-stage/';F=sorted(os.path.relpath(os.path.join(r,f),T+'tree') for r,_,g in os.walk(T+'tree') for f in g);since=max(os.path.getmtime(T+'tree/'+f) for f in F);now=time.time();z=lambda t:time.strftime('%d.%H:%M:%S',time.localtime(t));K={'same':0,'not there':0};O=[]
for i in range(0,len(F),12):
    for p,v in ask_mac.read(m,F[i:i+12]).items():
        if v is None:K['not there']+=1
        elif v['data']==open(T+'tree/'+p,'rb').read():K['same']+=1
        else:O.append((v['mtimeMs']/1000,p))
D=sorted({os.path.dirname(f) for f in F});E=[]
for i in range(0,len(D),40):
    for d,v in ask_mac.listing(m,D[i:i+40]).items():E+=[(e[3]/1000,d+'/'+e[0]) for e in v or [] if e[1]=='f']
E.sort();print(len(F),'files on',m,'|',K,'| other text',len(O));[print('   ',z(t),p[-95:]) for t,p in sorted(O)]
print('last written in these folders:');[print('   ',z(t),p[-95:],'(not in the stage)' if p not in F else '') for t,p in E[-6:]];print('quiet for',round((now-E[-1][0])/60),'minutes' if E else '')
