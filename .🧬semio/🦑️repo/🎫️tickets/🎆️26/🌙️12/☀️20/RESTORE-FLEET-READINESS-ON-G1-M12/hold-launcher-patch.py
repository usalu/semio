"""🧷 Draft the launcher-side fence against an unsupported replica writer."""

import difflib
import hashlib
from pathlib import Path
import subprocess
import sys

source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs")
reader = r'''/** 🎚️ Read one local publication control record without accepting malformed or partial data. */
function publicationRecordBootStateV1(file){
 let descriptor,present=false;
 try{
  const marker=lstatSync(file);
  present=true;
  if(!marker.isFile()||marker.size>4096)return "invalid";
  descriptor=openSync(file,"r");
  const before=fstatSync(descriptor);
  if(!before.isFile()||before.dev!==marker.dev||before.ino!==marker.ino||before.size>4096)return "invalid";
  const buffer=Buffer.alloc(4097);
  const bytes=readSync(descriptor,buffer,0,buffer.length,0);
  const after=fstatSync(descriptor);
  if(bytes!==before.size||after.size!==before.size||after.mtimeMs!==before.mtimeMs||after.ctimeMs!==before.ctimeMs)return "invalid";
  const text=buffer.subarray(0,bytes).toString("utf8");
  const match=/^[ \t\r\n]*\{[ \t\r\n]*("(?:[^"\\\x00-\x1f]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*")[ \t\r\n]*:[ \t\r\n]*(1|true|false)[ \t\r\n]*,[ \t\r\n]*("(?:[^"\\\x00-\x1f]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*")[ \t\r\n]*:[ \t\r\n]*(1|true|false)[ \t\r\n]*\}[ \t\r\n]*$/.exec(text);
  if(match===null||JSON.parse(match[1])===JSON.parse(match[3]))return "invalid";
  const record=JSON.parse(text);
  if(record?.version!==1||typeof record.held!=="boolean")return "invalid";
  return record.held?"held":"released";
 }catch(error){return !present&&error?.code==="ENOENT"?"absent":"invalid";}
 finally{if(descriptor!==undefined)closeSync(descriptor);}
}

/** 🔒 The durable latch takes precedence over a removed or cleared hold request. */
export function publicationHoldBootStateV1(root){
 const cache=join(root,".cache","f");
 const fence=publicationRecordBootStateV1(join(cache,"publication-hold-fence.json"));
 if(fence==="invalid"||fence==="released")return "invalid";
 const marker=publicationRecordBootStateV1(join(cache,"publication-hold.json"));
 return marker==="invalid"?"invalid":fence==="held"?"held":marker;
}

/** 🛂 A held worktree starts only an installed native binary with exact proven hold capability. */
export function publicationHoldMayStartV1(entry,root,native){
 const hold=publicationHoldBootStateV1(root);
 if(hold==="absent"||hold==="released")return true;
 if(hold==="invalid"||native?.command!==nativeFileV1(entry))return false;
 const gate=readJson(gateFileV1(entry)),digest=fileShaV1(native.command);
 return digest!==undefined&&gate?.ok===true&&gate.sha256===digest&&gate.publicationHoldProtocol===1;
}

'''
guard = ''' const publicationBlocked=()=>{
   const reason="The publication hold needs a verified replica writer";
   state.set({phase:"waiting",source:null,digest:null,base:null,reason});
   say(`${reason} / Die Veröffentlichungssperre benötigt einen geprüften Replika-Schreiber`);
   return {kind:"none"};
 };
 if(publicationHoldBootStateV1(root)==="invalid")return publicationBlocked();
 const run=async(spec)=>{
  if(!publicationHoldMayStartV1(entry,root,spec.native))return publicationBlocked();
'''


def replace_once(text, anchor, replacement):
    """📌 Stop when the audited launcher anchor is absent or ambiguous."""
    if text.count(anchor) != 1:
        raise ValueError(f"launcher anchor changed: {anchor.strip()}")
    return text.replace(anchor, replacement, 1)


def main(output):
    """🧾 Produce only a patch and base digest, leaving every source file in place."""
    raw = source.read_bytes()
    before = raw.decode()
    if before.encode() != raw:
        raise ValueError("launcher encoding changed")
    after = replace_once(before, "readdirSync,readFileSync,realpathSync", "readdirSync,readFileSync,readSync,realpathSync")
    anchor = 'const engineWordV1=entry=>{try{return readFileSync(join(entry,"engine"),"utf8").trim()||"auto";}catch{return "auto";}};\n\n'
    after = replace_once(after, anchor, anchor + reader)
    run = " const run=async(spec)=>{\n"
    after = replace_once(after, run, guard)
    recovery = ' if(settleDeadRecoveryV1(root,context.storeRoot(),native!==undefined)==="abandon")'
    after = replace_once(after, recovery, ' if(!publicationHoldMayStartV1(entry,root,native))return publicationBlocked();\n' + recovery)
    fallback = '  say(`The native daemon does not start (${first.reason}), the script daemon runs instead / Der native Daemon startet nicht (${first.reason}), stattdessen läuft der Skript-Daemon`);\n'
    after = replace_once(after, fallback, '  if(!publicationHoldMayStartV1(entry,root,undefined))return publicationBlocked();\n' + fallback)
    if source.read_bytes() != raw:
        raise ValueError("launcher source changed during the draft")
    subprocess.run(
        ["repo", "tools", "exec", "--light", "node", "--", "--input-type=module", "--check", "-"],
        input=after.encode(), check=True, timeout=15,
    )
    patch = "".join(difflib.unified_diff(
        before.splitlines(keepends=True), after.splitlines(keepends=True),
        fromfile=f"a/{source.as_posix()}", tofile=f"b/{source.as_posix()}",
    ))
    with Path(output).open("x", encoding="utf-8", newline="") as stream:
        stream.write(patch)
    print("base_sha256", hashlib.sha256(raw).hexdigest())
    print("patch_sha256", hashlib.sha256(patch.encode()).hexdigest())


if __name__ == "__main__":
    main(sys.argv[1])
