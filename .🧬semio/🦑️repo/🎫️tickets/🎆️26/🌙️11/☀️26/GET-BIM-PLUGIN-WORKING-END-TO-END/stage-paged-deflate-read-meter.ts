import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";
const generated=join(import.meta.dir,"🗑️generated"),stage="zcv-deflate-paged-source",output=join(generated,"paged-deflate-read-meter");
const sha=(body:string|Buffer)=>createHash("sha256").update(body).digest("hex");
function verified(path:string,digest:string):Buffer {
  if(!lstatSync(path).isFile())throw Error("Non-regular source "+path);
  const bytes=readFileSync(path);
  if(sha(bytes)!==digest)throw Error("Changed source "+path);
  return bytes;
}
function replace(body:string,before:string,after:string):string {
  if(body.split(before).length!==2)throw Error("Unexpected occurrence count for "+before);
  return body.replace(before,()=>after);
}
if(existsSync(output))throw Error("Destination exists");
const source=join(generated,stage);
const [path,live,,parent]=JSON.parse(verified(join(source,"updates.json"),"b8f4fc02cf89b084356b6607611954bd6f6cc7e6bb520699d92a519be21dbe45").toString())[0];
verified(path,live);
let body=verified(join(source,"tree",path),parent).toString();
body=replace(body,"    pub fn input_len(&self)",`    fn accepts_input_byte(&self) -> bool {
        self.phase() == RetainedDeflatePhase::Input
            && self.received - self.position < MAX_MATCH + 2
            && !self.finished_input
    }
    pub fn input_len(&self)`);
body=replace(body,"        let read = source.source_work(self.at)?;",
  "        let input_work = self.input_work(source)?;");
body=replace(body,".checked_add(read).and_then(|work| work.checked_add(8))",
  ".checked_add(input_work)");
body=replace(body,"    /// ⏱️ Counts or emits one canonical compressor turn; count output never leaves this owner.",`    fn input_work(&self, source: &S) -> Result<u64, ValueError> {
        if self.at >= source.source_len() || !self.encoder.accepts_input_byte() { return Ok(0); }
        source.source_work(self.at)?.checked_add(8).ok_or_else(|| invalid("Deflate input work quote overflow"))
    }
    /// ⏱️ Counts or emits one canonical compressor turn; count output never leaves this owner.`);
body=replace(body,`        let mut pending = raw.source_byte(self.at, effect)?;
        if self.at < raw.source_len() && pending.is_none() { return Err(invalid("Deflate source yielded no admitted byte")); }`,
`        let mut pending = if self.at < raw.source_len() && self.encoder.accepts_input_byte() {
            if !effect.performed(8)? { return Ok(Default::default()); }
            Some(raw.source_byte(self.at, effect)?.ok_or_else(|| invalid("Deflate source yielded no admitted byte"))?)
        } else {
            None
        };`);
const pending=mkdtempSync(output+"-");
const file=join(pending,"tree",path);
mkdirSync(dirname(file),{recursive:true});writeFileSync(file,body);
const manifest=JSON.stringify([[path,live,parent,sha(body)]])+"\n";
writeFileSync(join(pending,"updates.json"),manifest);
renameSync(pending,output);
console.log(JSON.stringify({manifest:sha(manifest),post:sha(body)}));
