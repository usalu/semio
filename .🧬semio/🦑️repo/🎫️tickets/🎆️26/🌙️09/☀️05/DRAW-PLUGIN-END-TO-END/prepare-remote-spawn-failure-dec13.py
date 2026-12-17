"""🧪 Extract the coordinator executor unchanged for a focused spawn-failure witness."""
from pathlib import Path
from zipfile import ZipFile
import json
t=Path(__file__).parent;g=t/"🗑️generated"
with ZipFile(g/"worker-stability-coordinator-2058-dec13-owned-reap-final-dependencies-peer.zip") as z:
 m=json.loads(z.read("manifest.json"));path=json.loads((t/"remote-owned-reap-all-paths-dec13.json").read_text())[0]
 s=z.read("peer/"+m["effective"][path]["sha256"]).decode()
 a=s.index("function execute(");b=s.index("\ntype Directory=",a)
 code=s[a:b].replace("function execute(","export function execute(",1)
 pre="""import {spawn} from "node:child_process";
type Collected={exitCode:number;stdout:Uint8Array;stderr:Uint8Array;timedOut:boolean;cancelled:boolean};
const LIMIT=64*1048576;
function killTree(_pid:number|undefined):void {}
"""
 (g/"remote-execute-baseline.ts").write_text(pre+code)
