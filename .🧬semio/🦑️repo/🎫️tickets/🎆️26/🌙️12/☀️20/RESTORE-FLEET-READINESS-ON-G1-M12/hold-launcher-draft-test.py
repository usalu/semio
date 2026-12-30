"""🧪 Exercise the exact proposed launcher selector with synthetic files only."""

import importlib.util
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.dont_write_bytecode = True
here = Path(__file__).parent
spec = importlib.util.spec_from_file_location("draft", here / "hold-launcher-patch.py")
draft = importlib.util.module_from_spec(spec)
spec.loader.exec_module(draft)

ports = '''
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {closeSync,fstatSync,lstatSync,mkdirSync,openSync,readFileSync,readSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const nativeFileV1=entry=>join(entry,"native",process.platform==="win32"?"repo.exe":"repo");
const gateFileV1=entry=>join(entry,"native","gate.json");
const fileShaV1=file=>{try{return hash(readFileSync(file));}catch{return undefined;}};
const readJson=file=>{try{return JSON.parse(readFileSync(file,"utf8"));}catch{return undefined;}};
'''
prove = '''
const {version,cases}=JSON.parse(readFileSync(process.argv[2],"utf8"));
assert.equal(version,1);
for(const [id,marker,writer,proof,expectedState,expectedPermission,fence] of cases){
 const root=join(process.argv[3],id,"w"),entry=join(process.argv[3],id,"e");
 const cache=join(root,".cache","f"),native=nativeFileV1(entry);
 mkdirSync(cache,{recursive:true});
 mkdirSync(join(entry,"native"),{recursive:true});
 const binary=Buffer.from("synthetic staged bytes");
 writeFileSync(native,binary);
 if(marker==="directory")mkdirSync(join(cache,"publication-hold.json"));
 else if(marker!==null)writeFileSync(join(cache,"publication-hold.json"),marker);
 if(fence!==undefined)writeFileSync(join(cache,"publication-hold-fence.json"),fence);
 if(proof!=="missing"){
  const gate={ok:true,sha256:proof==="mismatch"?"f".repeat(64):hash(binary)};
  if(proof!=="old")gate.publicationHoldProtocol=1;
  writeFileSync(gateFileV1(entry),JSON.stringify(gate));
 }
 const candidate=writer==="script"?undefined:{command:writer==="installed"?native:join(entry,"external")};
 assert.equal(publicationHoldBootStateV1(root),expectedState,id);
 assert.equal(publicationHoldMayStartV1(entry,root,candidate),expectedPermission,id);
}
console.log(cases.length+" isolated launcher selector cases passed");
'''

with TemporaryDirectory(dir=here / "🗑️generated", prefix="b-") as directory:
    subprocess.run(
        ["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "-", str(here / "hold-launcher-cases.json"), directory],
        input=(ports + draft.reader + prove).encode(), check=True, timeout=15,
    )
