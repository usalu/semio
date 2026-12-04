"""🔌 Exercise a real MCP build query and bounded cancellation through persistent stdio."""
import json, os, queue, subprocess, sys, threading, time
from pathlib import Path

root = next(p for p in Path(__file__).resolve().parents if (p / 'Cargo.toml').exists())
exe = Path(sys.argv[1]).resolve()
proc = subprocess.Popen([exe,'mcp','--repo',root], cwd=root, env=dict(os.environ, SEMIO_LANGUAGE='en'),
                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
incoming = queue.Queue()
def read():
    for line in proc.stdout:
        incoming.put(json.loads(line))
    incoming.put(None)
threading.Thread(target=read,daemon=True).start()

def frame(method, params, rid=None):
    data = dict(jsonrpc='2.0', method=method, params=params)
    if rid is not None: data['id'] = rid
    proc.stdin.write(json.dumps(data)+'\n')
    proc.stdin.flush()
def receive(rid, timeout=15):
    end=time.monotonic()+timeout
    while True:
        response=incoming.get(timeout=max(0,end-time.monotonic()))
        if response is None: raise RuntimeError('server closed unexpectedly')
        if response.get('id')==rid: return response
        print('notification',response.get('method'),str(response.get('params',{}).get('message',''))[:100],flush=True)

try:
    frame('initialize',dict(protocolVersion='2025-11-25',capabilities={},clientInfo=dict(name='repo-native-probe',version='1')),1)
    init=receive(1)['result']
    print('capabilities', sorted(init['capabilities']),flush=True)
    frame('notifications/initialized',{})
    frame('tools/call', dict(name='run', arguments=dict()),2)
    assert receive(2)['result']['isError']
    frame('tools/call', dict(name='tools_list',arguments={'language':'en','agent':'repo-native-probe'},_meta={'progressToken':'p'}),3)
    try: result=receive(3,25)
    except queue.Empty:
        frame('notifications/cancelled',dict(requestId=3))
        result=receive(3,40)
        assert result['error']['code']==-32800, result
        print('cancelled slow build via MCP',flush=True)
    else:
        body=result['result']['structuredContent']
        print('result',body['command'],body['exitCode'],body['agent'],str(body.get('hint',''))[:160],flush=True)
        assert body['ok'] and body['operation']=='tools' and body['command'][:3]==['repo','tools','list'], body
finally:
    proc.stdin.close()
    try: proc.wait(timeout=10)
    except subprocess.TimeoutExpired:
        proc.kill();proc.wait()
