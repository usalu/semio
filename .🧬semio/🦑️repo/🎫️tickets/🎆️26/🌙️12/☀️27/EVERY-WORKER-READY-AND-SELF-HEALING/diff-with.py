"""🔬️ Shows how a file on one machine differs from live. Reads only. Usage: diff-with.py <machine> <path>…"""
import base64,difflib,json,os,subprocess,sys
os.environ['SEMIO_REPO_SELF_REINSTALL']='off';m=sys.argv[1];P=[os.path.normpath(p) for p in sys.argv[2:]]
o=subprocess.run(['repo','fleet','mesh','call','g1-'+m,'read','--json','--language=en','--input='+json.dumps({'paths':P},ensure_ascii=False)],capture_output=True,text=True,timeout=55).stdout;r=json.loads(o[o.index('{'):])
for x in r.get('data',r).get('result',r)['rows']:
    a=open(x['path']).read().splitlines() if os.path.exists(x['path']) else [];b=base64.b64decode(x.get('base64') or '').decode().splitlines();print('=====',m,x['path'][-90:],'live',len(a),'there',len(b))
    for l in difflib.unified_diff(a,b,'live',m,lineterm='',n=0):print(l[:260])
