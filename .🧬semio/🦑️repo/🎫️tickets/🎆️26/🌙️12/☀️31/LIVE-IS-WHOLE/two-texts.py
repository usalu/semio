"""🪞️ Shows, for one file, which Mac has live's text right now and what every other text has that live lacks, with the time each was written and the sendings of the last hours. Reads only. Usage, from the checkout root: python3 -I two-texts.py <file> [lines to show, 40]"""
import difflib,hashlib,os,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
p=sys.argv[1];most=int((sys.argv[2:] or ['40'])[0]);L=open(p,'rb').read() if os.path.isfile(p) else b'';clock=lambda s:time.strftime('%d. %T',time.localtime(s));seen={}
print('live',hashlib.sha256(L).hexdigest()[:8] if L else 'ABSENT',clock(os.path.getmtime(p)) if L else '')
for m in('m01','m07','m10','m14','m15','m16','m18','m21'):
    r=ask_mac.read('g1-'+m,[p])[p]
    if not r:print(m,'-');continue
    h=r['sha256'];d=list(difflib.unified_diff(r['data'].decode().split('\n'),L.decode().split('\n'),lineterm='',n=0))[2:]
    print(m,h[:8],clock(r['mtimeMs']/1000),'EQUALS LIVE' if r['data']==L else f"{sum(l[0]=='-' for l in d)} lines live lacks, {sum(l[0]=='+' for l in d)} of live it lacks")
    if r['data']!=L:seen.setdefault(h,(m,d))
for h,(m,d) in seen.items():print('=====',h[:8],m,': - is theirs, + is live');print('\n'.join(l[:200] for l in d[:most]))
print('===== sent');print('\n'.join(l[:44] for l in subprocess.run(['python3','-I',T+'/who-sent.py','6',p],capture_output=True,text=True).stdout.split('\n')[-10:]))
