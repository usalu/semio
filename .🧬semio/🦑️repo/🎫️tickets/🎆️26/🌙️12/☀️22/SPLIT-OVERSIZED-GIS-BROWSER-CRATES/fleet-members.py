"""🧭️ Lists renderer, flow and plugin workspace members that a reachable peer has and this tree lacks (read-only)."""
import base64,concurrent.futures as f,json,os,pathlib,re,subprocess,sys
root=pathlib.Path(sys.argv[1]);scope=re.compile('📺️renderer|🌊️flow|🔌️plugin')
rows=lambda t:{l for l in re.findall(r'^    "([^"]+)",',t,re.M) if scope.search(l)}
mine=rows((root/'Cargo.toml').read_text())
def one(o):
    try:
        out=subprocess.run(['repo','fleet','mesh','call',o,'read','--input=-'],input=json.dumps({'paths':['Cargo.toml']}),capture_output=True,text=True,cwd=root,timeout=60,env={**os.environ,'SEMIO_LANGUAGE':'en'}).stdout
        r=json.loads(out[out.index('{'):out.rindex('}')+1])['result']['rows'][0];t=rows(base64.b64decode(r['base64']).decode());return o,sorted(t-mine),sorted(mine-t)
    except Exception as e:return o,[repr(e)[:160]],[]
with f.ThreadPoolExecutor(8) as ex:
    for o,more,less in ex.map(one,sys.argv[2].split(',')):print('##',o,'only there:',more or '-','| only here:',len(less))
