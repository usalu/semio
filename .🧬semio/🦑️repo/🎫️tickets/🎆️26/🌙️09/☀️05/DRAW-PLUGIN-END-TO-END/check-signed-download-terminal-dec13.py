"""🧪 Exercise actual staged custody and dispatch terminal path with bounded stubs."""
from pathlib import Path
from zipfile import ZipFile
import subprocess,tempfile,json
T=Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="signed-terminal-",dir=T/"🗑️generated") as d:
 out=Path(d)
 subprocess.run(["repo","tools","exec","--light","python","--",str(T/"build-signed-download-batch-dec13.py"),str(out)],check=True)
 dispatch=(out/"dispatch.ts").read_text();dispatch=dispatch[dispatch.index("export class ReservationActionDispatch"):]
 tests=(out/"test.ts").read_text();tests=tests[tests.index('test("terminal custody retries wake'):]
 with ZipFile(T/"🗑️generated/wgpu-typed-download-confirmed-close-dec13.zip") as z:
  hits=[n for n in z.namelist() if n.endswith("🎯️action-dispatch/🧪️tests/🔣️.json")]
  if hits: fixture=json.loads(z.read(hits[0]))
  else: fixture=json.loads(Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/🎯️action-dispatch/🧪️tests/🔣️.json").read_text())
 prefix='''import { test, expect } from "bun:test";
import { SignedDownloadCustody } from "./custody.ts";
const fixture=FIXTURE;
const BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION=fixture.owner.appChannelVersion;
const parseBrowserActorActionRequestV1=(v:any)=>v;
const browserActorActionDisposition=(request:any,outcome:string,_n:number,_c:unknown,_e?:unknown,reason?:string)=>({...request,kind:"browser-actor-action-result",outcome,reason});
const browserActorAdmissionRefusalReasonV1=(s:string)=>s;
class BrowserActorGuestRefusalV1 extends Error {detail:unknown}
'''.replace("FIXTURE",json.dumps(fixture))
 (out/"terminal.test.ts").write_text(prefix+dispatch+"\n"+tests)
 subprocess.run(["repo","tools","exec","--light","bun","--","test","./terminal.test.ts"],cwd=out,check=True)
