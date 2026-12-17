"""🛡️ Prepare the host memory warden admission change against exact live bases."""
import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket, host = map(Path, sys.argv[1:])
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
gate_path = host / '🎫️gate/🟦️.ts'
schema_path = host / '🧬️schema/🔣️.json'

def change(body, find, put):
    assert body.count(find) == 1, find
    return body.replace(find, put, 1)

gate = gate_path.read_text(encoding='utf-8')
gate = change(gate, 'hostRequestNeverFitsV1,hostAncestorDeadlockV1', 'hostRequestNeverFitsV1,hostFloorMegabytesV1,hostAncestorDeadlockV1')
gate = change(gate, '''   if(held!==null){
    if(options.immediate===true)throw notAdmittedAtOnceV1(request.operation,"warden",environment);
    if(now()-lastProgress>=policy.wait.progressMilliseconds){''', '''   if(held!==null){
    if(options.immediate===true)throw notAdmittedAtOnceV1(request.operation,"warden",environment);
    const total=host.totalMegabytes,floor=hostFloorMegabytesV1(policy,host);
    if(hostRequestNeverFitsV1(policy,host,request)){
     const minimum=request.minimumMegabytes??request.fixedMegabytes+request.minimumJobs*request.perJobMegabytes;
     const capacity=Math.floor(Math.max(0,total-floor)*policy.memory.budgetBasisPoints/10000);
     throw hostCapacityErrorV1("memoryNeverFits",{operation:request.operation,minimum,total,floor,capacity,needed:minimum+floor},environment);
    }
    const waited=now()-arrivedAtMs,limit=hostWaitDeadlineMillisecondsV1(policy,request.priority);
    if(waited>=limit){
     throw hostCapacityErrorV1("memoryWardenWaitedOut",{operation:request.operation,seconds:Math.round(waited/1000),limit:Math.round(limit/1000)},environment);
    }
    if(now()-lastProgress>=policy.wait.progressMilliseconds){''')

schema = schema_path.read_text(encoding='utf-8')
schema = change(schema, '            "memoryWaitedOut",\n', '            "memoryWaitedOut",\n            "memoryWardenWaitedOut",\n')
schema = change(schema, '''            "memoryWaitedOut": {
              "type": "string"
            },''', '''            "memoryWaitedOut": {
              "type": "string"
            },
            "memoryWardenWaitedOut": {
              "type": "string"
            },''')
for following, message in (
    ('"{operation} needs at least', '{operation} was held by the host memory warden for {seconds} s (admission limit {limit} s). Retry after pressure subsides or use another worker.'),
    ('"{operation} braucht mindestens', '{operation} wurde vom Speicherwächter des Rechners {seconds} s lang zurückgehalten (Zulassungsgrenze {limit} s). Bei nachlassendem Speicherdruck erneut versuchen oder einen anderen Worker einsetzen.'),
):
    marker = '            "memoryWaitedOut": '+following
    at = schema.index(marker)
    end = schema.index('\n', at) + 1
    schema = schema[:end] + '            "memoryWardenWaitedOut": ' + json.dumps(message, ensure_ascii=False) + ',\n' + schema[end:]
json.loads(schema)

sources = {gate_path:gate, schema_path:schema}
output = generated/'host-warden-admission-stage-dec12.zip'
digest = lambda data: hashlib.sha256(data).hexdigest()
bases = {str(path): digest(path.read_bytes()) for path in sources}
with zipfile.ZipFile(output, 'x', zipfile.ZIP_DEFLATED) as z:
    for path, data in sources.items():
        z.writestr('tree/'+str(path), data.encode())
    z.writestr('stage.json', json.dumps({
        'version':1, 'id':'host-warden-admission-dec12', 'lane':'agent',
        'title':'Bound Worker Memory Admission', 'bases':bases, 'deletes':[],
    }, ensure_ascii=False))
with zipfile.ZipFile(output) as z:
    assert z.testzip() is None
print(digest(output.read_bytes()), output)
