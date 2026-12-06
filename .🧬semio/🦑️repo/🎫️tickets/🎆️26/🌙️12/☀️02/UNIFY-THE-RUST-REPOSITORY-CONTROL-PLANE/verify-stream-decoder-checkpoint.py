"""🌊 Check a bounded decoder continuation against an uninterrupted WHATWG TextDecoder."""
import base64
import sys
import codecs
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).parent
rows = []
root = next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
fixture = next(root.glob("*framework/*products/*repo/*modules/*library/*build/*remote-execution/*offload/*checkout-test/*tests/*stream/🔣️checkpoint.json"))
messages = [bytes.fromhex(message) for message in json.loads(fixture.read_bytes())["messages"]]
def unfinished(prefix):
    for length in range(min(3,len(prefix)),0,-1):
        suffix=prefix[-length:]
        lead=suffix[0]
        width=2 if 0xc2<=lead<=0xdf else 3 if 0xe0<=lead<=0xef else 4 if 0xf0<=lead<=0xf4 else 0
        if width<=length: continue
        extra=bytes([0xa0 if lead==0xe0 else 0x90 if lead==0xf0 else 0x80])+b"\x80"*(width-2)
        try:
            if len((suffix+extra[length-1:]).decode("utf-8"))==1:return suffix
        except UnicodeDecodeError:pass
    return b""
for message in messages:
    for marker in (b"", codecs.BOM_UTF8):
        wire = marker + message
        for split in range(len(wire)+1):
            pending=unfinished(wire[:split])
            prefix=wire[:split-len(pending)].decode("utf-8","replace")
            rows.append({"wire":wire.hex(),"split":split,"started":bool(prefix),"pending":pending.hex()})
if len(sys.argv)>1:
    nonce="0"*32
    for row in rows:
        body=bytes.fromhex(row["wire"])[:row["split"]]
        frame=dict(version=1,nonce=nonce,index=0,offset=0,origin="worker",last=True,
                   data=base64.b64encode(body).decode("ascii"))
        request=json.dumps({"nonce":nonce})+"\n"+json.dumps({"chunk":json.dumps(frame)})+"\n"
        run=subprocess.run([sys.argv[1],"--native-fleet-output-stream"],input=request,text=True,
                           capture_output=True,check=True,timeout=5)
        ready,answer=map(json.loads,run.stdout.splitlines())
        expected={"started":row["started"],"pending":list(bytes.fromhex(row["pending"]))}
        assert ready=={"ready":True} and answer["checkpoint"]==expected,(row,answer)
        row["text"]=answer["text"]
javascript = """
const cases=await Bun.stdin.json();
for(const row of cases){
 const bytes=Buffer.from(row.wire,"hex"),decoder=new TextDecoder();
 const shown=decoder.decode(bytes.subarray(0,row.split),{stream:true});
 if(row.text!==undefined&&row.text!==shown)throw Error(JSON.stringify(row));
 const expected=decoder.decode(bytes.subarray(row.split));
 const restored=new TextDecoder("utf-8",{ignoreBOM:row.started});
 const premature=restored.decode(Buffer.from(row.pending,"hex"),{stream:true});
 if(premature!==""||expected!==restored.decode(bytes.subarray(row.split)))throw Error(JSON.stringify(row));
}
console.log(JSON.stringify({checkpointSplits:cases.length,maximumPendingBytes:Math.max(...cases.map(row=>row.pending.length/2))}));
"""
result=subprocess.run(["repo","--lang=en","tools","exec","--light","bun","--","-e",javascript],
                      input=json.dumps(rows),text=True,capture_output=True)
if result.returncode: raise RuntimeError(result.stderr)
print(result.stdout.strip())
