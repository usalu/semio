"""⚖️ Reads files on machines (gate verb read, changes nothing), four machines at once, and compares their checksum with live. Usage: same-as-live.py <m07,m18> <path>..."""
import os;os.environ['SEMIO_REPO_SELF_REINSTALL']='off'
import hashlib,json,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
M,P=sys.argv[1].split(','),sys.argv[2:];os.chdir('/Users/ueli/Documents/semio')
L=[hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None for p in P]
def ask(m):
    rows,todo={},list(P)
    try:
      while todo:
        t=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--language=en','--input=-'],input=json.dumps({'paths':todo},ensure_ascii=False).encode(),capture_output=True,timeout=110).stdout.decode(errors='replace');r=json.JSONDecoder().raw_decode(t[t.index('{"ok"'):])[0]['result'];left=r['rest'];n=len(todo)-len(left)
        if n<1 or todo[n:]!=left or len(r['rows'])!=n:return 'incomplete answer'
        rows.update(zip(todo,r['rows']));todo=left
      return [rows[p] for p in P]
    except Exception as e: return type(e).__name__
with ThreadPoolExecutor(4) as pool:
    for m,R in zip(M,pool.map(ask,M)):
        if isinstance(R,str): print(m,'no answer',R,flush=True);continue
        d=[(p,x) for p,l,x in zip(P,L,R) if x.get('sha256')!=l];print(m,len(P)-len(d),'of',len(P),'same as live',flush=True)
        for p,x in d: print('   OTHER',str(x.get('sha256') or x.get('error'))[:60],time.strftime('%d.%m %H:%M',time.localtime(x['mtimeMs']/1000)) if 'mtimeMs' in x else '',p[-80:],flush=True)
