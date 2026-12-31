"""💽️ What takes the room on each worker, from its published inventory. Reads only. Usage: disk-users.py [m03,m06] [rows]"""
import json,os,sys,time
S='/Users/Shared/semio-store/v1/origins/'
only=['g1-'+x for x in sys.argv[1].split(',')] if len(sys.argv)>1 else sorted(os.listdir(S))
def show(v,d=0,k=''):
    if isinstance(v,dict):
        for a,b in list(v.items())[:40]:
            if isinstance(b,(dict,list)):print(' '*d+a+':');show(b,d+2)
            else:print(' '*d+f'{a}: {str(b)[:160]}')
    elif isinstance(v,list):
        for b in v[:int(sys.argv[2]) if len(sys.argv)>2 else 12]:print(' '*d+'- '+json.dumps(b,ensure_ascii=False)[:330])
        if len(v)>12:print(' '*d+f'({len(v)} rows)')
for m in only:
    p=S+m+'/inventory.json'
    try:v=json.load(open(p))
    except Exception as e:print('==',m,e);continue
    print('==',m,'age min',round((time.time()-os.stat(p).st_mtime)/60));show(v,1)
