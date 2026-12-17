import argparse, base64, glob, hashlib, json, os, queue, shutil, subprocess, sys, tempfile, threading, time
from math import isfinite
from pathlib import Path

ROOT = Path.cwd()
TICKET = Path(__file__).parent
RETAINED = {'maximumItems':100000,'maximumCopyBytes':16777216,'maximumCapacityBytes':16777216,'maximumReleaseBytes':16777216,'maximumDepth':128}

def one(pattern):
    found = glob.glob(str(ROOT / pattern))
    if len(found) != 1: raise RuntimeError(f'{pattern}: {found}')
    return found[0]

def snapshot_digest(result):
    content = result['untrusted']['content']
    pack = base64.b64decode(content['packBase64'],validate=True)
    spr = base64.b64decode(content['sprBase64'],validate=True)
    if len(pack) != result['packBytes'] or len(spr) != result['sprBytes']: raise ValueError('snapshot length mismatch')
    digest = hashlib.sha256(pack+spr).hexdigest()
    if digest != result['untrusted']['provenance']['revision']['contentSha256']: raise ValueError('snapshot digest mismatch')
    return digest

def capability(result, kind, command):
    if result.get('nextCursor'): raise ValueError('capability search is incomplete')
    matches = []
    for row in result.get('results',[]):
        value = row.get('id') or row.get('capabilityId') or row.get('toolId')
        if row.get('artifactKind') == kind and isinstance(value,str) and value.endswith('.cmd.'+command): matches.append(value)
    if len(matches) != 1: raise ValueError(f'expected one {kind} {command} capability, found {matches}')
    return matches[0]

def inference_declaration(listing, kind):
    declared = listing.get('declared')
    if listing.get('nextCursor') not in (None, '') or not isinstance(declared, list) or not all(isinstance(row, dict) for row in declared):
        raise ValueError('inference listing is malformed or incomplete')
    services = [row for row in declared if row.get('artifactKind') == kind]
    if kind == 's.gis.gismap':
        expected_schema = 's.gis.gismap.inference'
        if len(services) == 1 and services[0].get('owner') == 'gis' and services[0].get('inferenceSchema') == expected_schema:
            return expected_schema
        raise ValueError('expected one GIS-owned Map inference declaration')
    if services:
        raise ValueError(f'unexpected inference declaration for {kind}')
    return None

def map_semantic(result, artifact_id, label, expected_count=None, coordinates=None):
    if result.get('artifactId')!=artifact_id or result.get('format')!='map:out': raise ValueError('map export identity or port mismatch')
    content=base64.b64decode(result['untrusted']['content']['contentBase64'],validate=True)
    if len(content)!=result['contentBytes']: raise ValueError('map export length mismatch')
    data=json.loads(content)
    positions=data.get('positions')
    if not isinstance(positions,list) or not all(isinstance(item,dict) for item in positions): raise ValueError('invalid map positions')
    hits=[item for item in positions if item.get('label')==label]
    present = coordinates is not None
    if len(hits)!=int(present): raise ValueError(f'expected {int(present)} matching labels; got {len(hits)}')
    if present and (hits[0].get('lon'), hits[0].get('lat')) != coordinates: raise ValueError('map export changed the edited coordinates')
    if expected_count is not None and len(positions)!=expected_count: raise ValueError(f'expected {expected_count} positions; got {len(positions)}')
    return {'positions':len(positions),'matchingLabels':len(hits),**({'coordinates':coordinates} if present else {})}

def terrain_mesh(content):
    document = json.loads(content)
    if not isinstance(document, dict) or document.get('schema') != 'mesh.document':
        raise ValueError('terrain scene export has the wrong schema')
    mesh = document.get('mesh')
    if not isinstance(mesh, dict):
        raise ValueError('terrain scene has no mesh')
    positions, normals, uvs, indices = (mesh.get(key) for key in ('positions', 'normals', 'uvs', 'indices'))
    if not all(isinstance(vector, list) for vector in (positions, normals, uvs, indices)):
        raise ValueError('terrain scene mesh vectors are missing')
    vertices, partial_vertex = divmod(len(positions), 3)
    triangles, partial_triangle = divmod(len(indices), 3)
    if vertices < 3 or triangles == 0 or partial_vertex or partial_triangle:
        raise ValueError('terrain scene mesh has incomplete topology')
    if len(normals) != 3 * vertices or len(uvs) != 2 * vertices:
        raise ValueError('terrain scene vertices, normals and UVs disagree')
    for vector in (positions, normals, uvs):
        if not all(type(value) is int or (type(value) is float and isfinite(value)) for value in vector):
            raise ValueError('terrain scene contains a nonfinite or nonnumeric coordinate')
    if not all(type(index) in (int, float) and 0 <= index < vertices and index == int(index) for index in indices):
        raise ValueError('terrain scene triangle refers to an invalid vertex')
    return {'vertices': vertices, 'triangles': triangles}


def verify_model(model, sources, plugin_id):
    receipt=json.loads((model/"🧾️receipt.json").read_text())
    manifest_path=model/"🧾️sources.json"
    manifest_bytes=manifest_path.read_bytes()
    manifest=json.loads(manifest_bytes)
    wasm_path=model/"📦️component.wasm"
    if (receipt["schema"],receipt["pluginId"],receipt["profile"],receipt["target"])!=("semio.plugin.component-receipt/v1",plugin_id,"prototype","wasm32-wasip2"):
        raise ValueError(f"unexpected {plugin_id} model receipt")
    if manifest["schema"]!="semio.plugin.component-sources/v1" or manifest["sourceTreeDigest"]!=receipt["sourceTreeDigest"]:
        raise ValueError("source tree digest differs from the component receipt")
    rows=sorted(manifest["rows"],key=lambda row:"\0".join(value or "" for value in row).encode("utf-8"))
    encoded=json.dumps(rows,ensure_ascii=False,separators=(",",":")).encode("utf-8")
    if hashlib.sha256(encoded).hexdigest()!=receipt["sourceTreeDigest"]:
        raise ValueError("source manifest rows differ from the component receipt")
    membership=dict(manifest["rows"])
    checked=[]
    for path in sources:
        name=path.resolve().relative_to(ROOT).as_posix()
        if hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=membership.get(name):
            raise ValueError(f"source hash differs from the published component for {name}")
        checked.append(name)
    with wasm_path.open("rb") as wasm:
        actual=hashlib.file_digest(wasm,"sha256").hexdigest()
    if wasm_path.stat().st_size!=receipt["wasmBytes"] or actual!=receipt["wasmSha256"]:
        raise ValueError("component bytes differ from the published receipt")
    return {"model":str(model.resolve()),"wasmSha256":actual,"sourceTreeDigest":receipt["sourceTreeDigest"],"verifiedSources":checked}

def native_environment(gis_model, stdio_model):
    catalog = ROOT/'✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'
    models = [
        {'pluginId': name, 'cratePath': Path(one('🌎️hub/*compositions/*'+name+'/*component/*packages/*rust')).relative_to(ROOT).as_posix(),
         'root': str(Path(path).resolve())}
        for name, path in [('gis', gis_model), ('stdio', stdio_model)]
    ]
    return dict(os.environ, SEMIO_REPO_ROOT=str(ROOT), SEMIO_PLUGIN_CATALOG=str(catalog),
                SEMIO_MCP_COMPONENT_MODELS=json.dumps({'version':1,'mode':'prototype','models':models}),
                SEMIO_LANGUAGE='en')


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('gis_model')
    parser.add_argument('--host',default=str(ROOT/'.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp'))
    parser.add_argument('--stdio-model',default=str(ROOT/'.cache/b/p/m/browser/prototype/component-models/ff2dca26f35d2cadeb93c740/383a33c97fb2d49500be9074'))
    parser.add_argument('--verify-source',action='append',type=Path,default=[])
    parser.add_argument('--verify-stdio-source',action='append',type=Path,default=[])
    parser.add_argument('--semantic-history',action='store_true')
    parser.add_argument('--kind',choices=('gismap','gisterrain'),action='append',default=[])
    parser.add_argument('--quick-baseline',action='store_true')
    parser.add_argument('--inference-calibration',type=Path)
    parser.add_argument('--inference-items',type=int,default=RETAINED['maximumItems'])
    parser.add_argument('--total-seconds',type=int,default=600)
    parser.add_argument('--stage-seconds',type=int,default=60)
    args=parser.parse_args()
    if args.total_seconds <= 0 or args.stage_seconds <= 0: parser.error('budgets must be positive')
    if args.inference_items <= 0 or args.inference_items > 4_294_967_295: parser.error('inference items must fit the guest wire')
    if args.inference_calibration and (args.quick_baseline or args.semantic_history or args.kind != ['gismap']): parser.error('calibration takes an existing Map workspace only')
    if args.quick_baseline and args.semantic_history: parser.error('quick baseline does not run semantic history')
    if args.verify_source or args.verify_stdio_source:
        try:
            proof=verify_model(Path(args.gis_model),args.verify_source,'gis')
            proof['stdio']=verify_model(Path(args.stdio_model),args.verify_stdio_source,'stdio')
            with Path(args.host).open("rb") as host:
                proof["hostSha256"]=hashlib.file_digest(host,"sha256").hexdigest()
        except (OSError,ValueError,KeyError,TypeError) as error:
            parser.error(f"model provenance failed: {error}")
        print(json.dumps({"provenance":proof},ensure_ascii=False),flush=True)
    generated=TICKET/'🗑️generated'; generated.mkdir(exist_ok=True)
    folder=Path(tempfile.mkdtemp(prefix='gis-mcp-probe-',dir=generated)).resolve()
    if args.inference_calibration:
        shutil.copytree(args.inference_calibration, folder/'workspace')
        print(json.dumps({'calibrationItems':args.inference_items,'sourceWorkspace':str(args.inference_calibration),'probeWorkspace':str(folder/'workspace')},ensure_ascii=False),flush=True)
    env=native_environment(args.gis_model,args.stdio_model)
    config='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/*config/'
    argv=[args.host,'stdio','--no-bridge','--folder',str(folder/'workspace'),'--scopes','workspace.read,artifact.write,inference.execute','--operation-policy',one(config+'*host-operation-policy.json'),'--host-driver-policy',one(config+'*host-driver-policy.json')]
    log=open(folder/'stderr.log','w')
    p=subprocess.Popen(argv,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=log,text=True,env=env)
    messages=queue.Queue(); results={}; request_id=0; deadline=time.monotonic()+args.total_seconds
    def read():
        for line in p.stdout:
            try: messages.put(json.loads(line))
            except ValueError: pass
        messages.put(None)
    threading.Thread(target=read,daemon=True).start()
    def send(value):
        p.stdin.write(json.dumps(value)+'\n'); p.stdin.flush()
    def request(method,params):
        nonlocal request_id
        request_id+=1; current=request_id
        if time.monotonic()>=deadline: raise TimeoutError('total deadline exhausted')
        send({'jsonrpc':'2.0','id':current,'method':method,'params':params})
        until=min(deadline,time.monotonic()+args.stage_seconds)
        while True:
            left=until-time.monotonic()
            if left<=0:
                send({'jsonrpc':'2.0','method':'notifications/cancelled','params':{'requestId':current,'reason':'probe deadline'}})
                raise TimeoutError('stage or total deadline exhausted')
            try: value=messages.get(timeout=left)
            except queue.Empty: continue
            if value is None: raise RuntimeError(f'host exited {p.poll()}')
            if value.get('id')==current:
                if 'error' in value: raise RuntimeError(str(value['error']))
                return value['result']
    def call(name,arguments):
        value=request('tools/call',{'name':name,'arguments':arguments})
        data=value.get('structuredContent') or json.loads(value.get('content',[{}])[0].get('text','{}'))
        if value.get('isError') or data.get('code'): raise RuntimeError(json.dumps(data,ensure_ascii=False)[:1500])
        return data
    def stage(key,fn,requires=()):
        blocked=[r for r in requires if results.get(r,{}).get('status')!='passed']
        if blocked: results[key]={'status':'blocked','because':blocked}
        else:
            start=time.monotonic()
            try:
                value=fn(); results[key]={'status':'passed','seconds':round(time.monotonic()-start,2)}
                if isinstance(value,str): results[key]['evidence']=value
                elif isinstance(value,dict): results[key]['evidence']={k:value[k] for k in ('status','artifactId','kind','format','contentBytes','valid','validation','capabilityId','revisionBefore','revisionAfter','members','complete','inferenceSchema','positions','matchingLabels','coordinates','vertices','triangles') if k in value}
                if isinstance(value,dict) and isinstance(value.get('payload'),dict): results[key]['evidence']['payload']={k:value['payload'][k] for k in ('positionCount','routeCount','regionCount','bounds') if k in value['payload']}
                print(json.dumps({'stage':key,**results[key]},ensure_ascii=False),flush=True)
                return value
            except Exception as error: results[key]={'status':'failed','seconds':round(time.monotonic()-start,2),'error':str(error)}
        print(json.dumps({'stage':key,**results[key]},ensure_ascii=False),flush=True)
        return None
    try:
        ready=stage('initialize',lambda:request('initialize',{'protocolVersion':'2025-06-18','capabilities':{},'clientInfo':{'name':'gis-isolated-probe','version':'1'}}))
        if ready is not None: send({'jsonrpc':'2.0','method':'notifications/initialized'})
        for short,command,input_data in [('gismap','addFeature',{'collection':'positions','label':'GIS MCP Probe','lon':8.5417,'lat':47.3769,'span':0.01}),('gisterrain','setExaggeration',{'value':2.0})]:
            if args.kind and short not in args.kind: continue
            kind='s.gis.'+short; aid='probe-'+short; prefix=short+':'
            def create():
                value=call('artifact_create',{'artifactId':aid,'kind':kind})
                if value.get('status')!='SUCCEEDED' or value.get('kind')!=kind or value.get('artifactId')!=aid: raise ValueError(str(value))
                return value
            if not args.inference_calibration: stage(prefix+'create',create,('initialize',))
            initial = 'initialize' if args.inference_calibration else prefix+'create'
            def open_artifact():
                value=call('artifact_open',{'artifactId':aid})
                if value.get('artifactId')!=aid or value.get('artifactKind')!=kind: raise ValueError('open identity mismatch')
                return value
            opened=None if args.quick_baseline else stage(prefix+'open',open_artifact,(initial,))
            def snap():
                value=call('artifact_snapshot',{'artifactId':aid})
                provenance=value['untrusted']['provenance']
                if value.get('artifactId')!=aid or provenance.get('artifactId')!=aid or provenance.get('artifactKind')!=kind: raise ValueError('snapshot identity mismatch')
                return snapshot_digest(value)
            before=stage(prefix+'snapshot',snap,(initial,))
            if args.quick_baseline: continue
            def validate():
                v=call('artifact_validate',{'artifactId':aid})
                if v.get('valid') is not True or v.get('validation')!='canonical-pair': raise ValueError(str(v))
                return v
            if not args.inference_calibration: stage(prefix+'validate',validate,(initial,))
            def export():
                port='map:out' if short=='gismap' else 'scene:out'
                request={'artifactId':aid,'format':port}
                v=call('artifact_export',request); data=base64.b64decode(v['untrusted']['content']['contentBase64'],validate=True)
                if v.get('artifactId')!=aid or v.get('format')!=port: raise ValueError('export identity or port mismatch')
                if not data or len(data)!=v['contentBytes']: raise ValueError('invalid export length')
                if port == 'scene:out': v.update(terrain_mesh(data))
                return v
            exported=None if args.inference_calibration else stage(prefix+'export',export,(initial,))
            schema=stage(prefix+'inference_list',lambda:inference_declaration(call('inference_list',{'artifactId':aid,'limit':100}),kind),(prefix+'open',))
            if results.get(prefix+'inference_list',{}).get('status')=='passed' and schema is None:
                results[prefix+'inference']={'status':'unsupported','reason':'no declared inference','listComplete':True}
                print(json.dumps({'stage':prefix+'inference',**results[prefix+'inference']}),flush=True)
            else:
                def infer():
                    v=call('inference_run',{'artifactKind':kind,'artifactId':aid,'inferenceSchema':schema,'pluginId':'gis','revision':0,'documentGeneration':0,'cancellationId':aid+'-infer','workUnits':1000000,'maximumElapsedMilliseconds':60000,'retainedPolicy':dict(RETAINED,maximumItems=args.inference_items)})
                    if v.get('status')!='SUCCEEDED' or v.get('complete') is not True or v.get('inferenceSchema')!=schema: raise ValueError(str(v))
                    if kind=='s.gis.gismap':
                        actual=v.get('payload',{})
                        expected={'positionCount':152,'routeCount':149,'regionCount':0}
                        if any(actual.get(k)!=x for k,x in expected.items()): raise ValueError(f'unexpected inference counts: {actual}')
                    return v
                stage(prefix+'inference',infer,(prefix+'inference_list',))
            if args.inference_calibration: continue
            if args.semantic_history and short=='gismap':
                def semantic(count=None,present=False):
                    return map_semantic(call('artifact_export',{'artifactId':aid,'format':'map:out'}),aid,input_data['label'],count,(input_data['lon'],input_data['lat']) if present else None)
                initial=stage(prefix+'semantic_before',lambda:map_semantic(exported,aid,input_data['label']),(prefix+'export',))
            def discover():
                return capability(call('capabilities_search',{'query':command,'artifactKind':kind,'limit':100}),kind,command)
            cap=stage(prefix+'capability',discover,('initialize',))
            def action():
                payload={'capabilityId':cap,'target':{'artifactRef':aid,'pluginId':'gis'},'context':{'locale':'en','terminology':'native'},'input':input_data}
                if opened.get('revision') is not None: payload['expectedRevision']=opened['revision']
                v=call('action_invoke',payload)
                if v.get('status')!='SUCCEEDED' or not v.get('undoToken'): raise ValueError(str(v))
                return v
            applied=stage(prefix+'action',action,(prefix+'open',prefix+'capability'))
            if args.semantic_history and short=='gismap':
                stage(prefix+'semantic_after_action',lambda:semantic(initial['positions']+1,True),(prefix+'semantic_before',prefix+'action'))
            def changed_snapshot(previous):
                digest=snap()
                if previous is not None and digest==previous: raise ValueError('snapshot digest did not change')
                return digest
            changed=stage(prefix+'snapshot_after_action',lambda:changed_snapshot(before),(prefix+'snapshot',prefix+'action'))
            def history(name):
                v=call(name,{'undoToken':applied['undoToken']})
                if not isinstance(v.get('members'),int) or v['members']<1: raise ValueError(str(v))
                return v
            stage(prefix+'undo',lambda:history('history_undo'),(prefix+'action',))
            if args.semantic_history and short=='gismap':
                stage(prefix+'semantic_after_undo',lambda:semantic(initial['positions'],False),(prefix+'semantic_before',prefix+'undo'))
            undone=stage(prefix+'snapshot_after_undo',lambda:changed_snapshot(changed),(prefix+'undo',prefix+'snapshot_after_action'))
            stage(prefix+'redo',lambda:history('history_redo'),(prefix+'undo',))
            if args.semantic_history and short=='gismap':
                stage(prefix+'semantic_after_redo',lambda:semantic(initial['positions']+1,True),(prefix+'semantic_before',prefix+'redo'))
            stage(prefix+'snapshot_after_redo',lambda:changed_snapshot(undone),(prefix+'redo',prefix+'snapshot_after_undo'))
    finally:
        p.terminate()
        try: p.wait(timeout=5)
        except subprocess.TimeoutExpired: p.kill(); p.wait()
        log.close()
        print(json.dumps({'summary':results,'diagnostics':str(folder/'stderr.log')},ensure_ascii=False),flush=True)
    return int(any(x['status'] in ('failed','blocked') for x in results.values()))

if __name__=='__main__': sys.exit(main())
