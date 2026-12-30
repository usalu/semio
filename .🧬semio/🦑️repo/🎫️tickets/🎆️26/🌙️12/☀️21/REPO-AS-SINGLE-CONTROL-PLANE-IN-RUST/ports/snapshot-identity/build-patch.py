"""🕰️ Writes `changes.patch`: the change time triggers a re-read of the content and is never part of the identity.
Usage: python3 -I build-patch.py <copy of the tree with `ports/snapshot-lane` applied> <this folder>"""
import pathlib,shutil,subprocess,sys,tempfile

tree,folder=map(pathlib.Path,sys.argv[1:3])
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/"
out=pathlib.Path(tempfile.mkdtemp())
texts={}

def edit(path,old,new,count=1):
    name=P+path
    if name not in texts:
        texts[name]=(tree/name).read_text()
        (out/"a"/name).parent.mkdir(parents=True,exist_ok=True); (out/"a"/name).write_text(texts[name])
    found=texts[name].count(old)
    assert found==count,(path,old,found)
    texts[name]=texts[name].replace(old,new)

def add(path,text): texts[P+path]=text

edit("🔣️.json",'"queuePollMilliseconds": 100\n  },','"queuePollMilliseconds": 100,\n    "rewriteSlackMilliseconds": 1000\n  },')
edit("🧬️schema/🔣️.json",'            "queuePollMilliseconds"\n','            "queuePollMilliseconds",\n            "rewriteSlackMilliseconds"\n')
edit("🧬️schema/🔣️.json",'''            "queuePollMilliseconds": {
              "type": "integer",
              "minimum": 1
            }
''','''            "queuePollMilliseconds": {
              "type": "integer",
              "minimum": 1
            },
            "rewriteSlackMilliseconds": {
              "type": "integer",
              "minimum": 0
            }
''')

edit("🟦️.ts","/** 🚷️ Whether a directory or file name never belongs",'''/** 🕰️ Whether the bytes of a file differ from the saved hash although its identity is the saved one. A program can set the modification time back but never the change time, so only a file whose change time is not older than `sinceMs` is read; the change time itself is no part of the identity. Never true for a link or without a saved hash. */
export function snapshotRewrittenV1(root:string,path:string,hash:string|null,sinceMs:number):boolean{
 try{
  const file=join(root,path),stat=lstatSync(file,{bigint:true});
  return hash!==null&&stat.isFile()&&stat.ctimeNs>=BigInt(Math.trunc(Math.max(0,sinceMs)))*1_000_000n&&createHash("sha256").update(readFileSync(file)).digest("hex")!==hash;
 }catch{return false;}
}

/** 🚷️ Whether a directory or file name never belongs''')

A="⏩️advance/🟦️.ts"
edit(A,"snapshotStatV1,snapshotWalkDirectoryV1,","snapshotStatV1,snapshotRewrittenV1,snapshotWalkDirectoryV1,")
edit(A,"return live===undefined?known===undefined:known!==undefined&&known[0]===snapshotFingerprintV1(live);","return live===undefined?known===undefined:known!==undefined&&known[0]===snapshotFingerprintV1(live)&&!snapshotRewrittenV1(root,path,known[1],0);")
edit(A," const changed=new Set<string>(),removed=new Set<string>(),extra="," const since=(state.advancedAtMs??state.verifiedAtMs)-limits.incremental.rewriteSlackMilliseconds;\n const changed=new Set<string>(),removed=new Set<string>(),extra=")
edit(A,"if(seen===undefined?row!==undefined:row?.[0]!==snapshotFingerprintV1(seen)){","if(seen===undefined?row!==undefined:row===undefined||row[0]!==snapshotFingerprintV1(seen)||snapshotRewrittenV1(root,path,row[1],since)){")
edit(A,'if(row===undefined||row[0]!==(typeof seen==="string"?seen:snapshotFingerprintV1(seen))){','if(row===undefined||row[0]!==(typeof seen==="string"?seen:snapshotFingerprintV1(seen))||snapshotRewrittenV1(root,path,row[1],since)){')
edit(A,"||!snapshotEntryMaterializedV1(paths.directory,path,known)){","||!snapshotEntryMaterializedV1(paths.directory,path,known)||snapshotRewrittenV1(root,path,known[1],since)){")

edit("🔏️seal/🦀️.rs","fn file_hash(","pub(crate) fn file_hash(")
edit("🔏️seal/🦀️.rs","/// 🗄️ The saved state of the persistent snapshot.","""impl State {
    /// 🕰️ The change time from which a file is read again although its identity is the saved one: the last consistent observation, less `slack_ms` for the coarse file clocks.
    pub fn since_ns(&self, slack_ms: u64) -> i128 {
        i128::from(self.advanced_at_ms.unwrap_or(self.verified_at_ms).saturating_sub(slack_ms)) * 1_000_000
    }
}

/// 🗄️ The saved state of the persistent snapshot.""")

B="🩹️apply/🦀️.rs"
edit(B,"    pub attempts: u32,\n    pub cancelled: &'a AtomicBool,\n}","    pub attempts: u32,\n    pub cancelled: &'a AtomicBool,\n    pub since_ns: i128,\n}")
edit(B,"let Request { root, base, belongs, touch, copied, attempts, cancelled } = *request;","let Request { root, base, belongs, touch, copied, attempts, cancelled, since_ns } = *request;")
edit(B,"if held.is_some() && entries.get(&path).is_some_and(|(print, _)| *print == identity(&live, link.as_deref())) {","if held.is_some() && entries.get(&path).is_some_and(|(print, hash)| *print == identity(&live, link.as_deref()) && !(live.is_file() && rewritten(&root.join(&path), stamp(&live)[3], hash.as_deref(), since_ns))) {")
edit(B,"/// 🏃️ Whether a regular file may be executed.","""/// 🕰️ Whether the bytes of the file `at` differ from the saved hash although its identity is the saved one. A program can set the modification time back but never the change time, so only a file whose change time is not older than `since_ns` is read; the change time itself is no part of the identity.
pub fn rewritten(at: &Path, changed_ns: i128, hash: Option<&str>, since_ns: i128) -> bool {
    changed_ns >= since_ns && hash.is_some_and(|hash| crate::seal::file_hash(at).is_ok_and(|live| live != hash))
}

/// 🏃️ Whether a regular file may be executed.""")

C="🔍️compare/🦀️.rs"
edit(C,"use crate::apply::identity_of;","use crate::apply::{identity_of, rewritten};")
edit(C,"threads: usize, cancelled: &AtomicBool,","threads: usize, since_ns: i128, cancelled: &AtomicBool,")
edit(C,"""            let mut found = found.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            let held = entries.get(path);
            if held.is_none_or(|(known, _)| *known != print) {""","""            let held = entries.get(path);
            let differs = held.is_none_or(|(known, hash)| *known != print || kind == Kind::File && rewritten(&root.join(path), i128::from(stamp.ctime), hash.as_deref(), since_ns));
            let mut found = found.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            if differs {""")

D="⏭️advance/🦀️.rs"
edit(D,"    let mut entries: Entries = seal::read_manifest(&files.manifest)?;\n","    let mut entries: Entries = seal::read_manifest(&files.manifest)?;\n    let since_ns = state.since_ns(bound(\"/incremental/rewriteSlackMilliseconds\"));\n")
edit(D,"&belongs, threads, call.cancelled,","&belongs, threads, since_ns, call.cancelled,")
edit(D,"cancelled: call.cancelled };\n    let applied","cancelled: call.cancelled, since_ns };\n    let applied")

E="🩺️verify/🦀️.rs"
edit(E,"closure.holds(path), 2, &stop,","closure.holds(path), 2, state.since_ns(bound(\"/incremental/rewriteSlackMilliseconds\")), &stop,")

edit("🔍️compare/🧪️tests/🦀️.rs","differences(&root, &entries, &belongs, 4, &cancelled,","differences(&root, &entries, &belongs, 4, i128::MAX, &cancelled,",2)
edit("🔍️compare/🧪️tests/🦀️.rs","attempts: 3, cancelled: &cancelled };","attempts: 3, cancelled: &cancelled, since_ns: i128::MAX };")
T="🩹️apply/🧪️tests/🦀️.rs"
edit(T,"attempts: 3, cancelled: &cancelled };","attempts: 3, cancelled: &cancelled, since_ns: i128::MAX };",texts.get(P+T,(tree/(P+T)).read_text()).count("attempts: 3, cancelled: &cancelled };"))
edit(T,"attempts: 1, cancelled: &cancelled };","attempts: 1, cancelled: &cancelled, since_ns: i128::MAX };")
texts[P+T]+='''
/// 🕰️ The cases of `🕰️rewritten/🔣️.json`: what the change time lets the base find, and what it must leave alone.
#[cfg(unix)]
#[test]
fn a_rewrite_is_found_by_its_change_time_and_nothing_else_is_reported() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    let cases: Value = serde_json::from_str(include_str!("🕰️rewritten/🔣️.json")).expect("shared cases");
    let now = || i128::try_from(SystemTime::now().duration_since(UNIX_EPOCH).expect("clock").as_nanos()).expect("nanoseconds");
    let pause = || std::thread::sleep(Duration::from_millis(30));
    let scratch = std::env::temp_dir().join(format!("snapshot-rewritten-{}", std::process::id()));
    for case in cases["cases"].as_array().expect("cases") {
        let (root, base) = (scratch.join("live"), scratch.join("base"));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&root).expect("root");
        fs::create_dir_all(&base).expect("base");
        let file = root.join("file");
        fs::write(&file, cases["before"].as_str().expect("before")).expect("write");
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).expect("mode");
        let cancelled = AtomicBool::new(false);
        let mut request = Request { root: &root, base: &base, belongs: &|_| true, touch: &|_| Ok(()), copied: &|_| {}, attempts: 3, cancelled: &cancelled, since_ns: i128::MAX };
        let mut entries = Entries::new();
        let first = apply(&request, &["file".to_string()], &mut entries, &mut |_, _| {}).expect("first");
        crate::seal::fill_hashes(&base, &root, &mut entries, &first.changed, &cancelled).expect("hashes");
        let modified = fs::metadata(&file).expect("metadata").modified().expect("modified");
        let keep = || fs::File::options().write(true).open(&file).expect("open").set_modified(modified).expect("time");
        pause();
        let mut since = now();
        pause();
        match case["act"].as_str().expect("act") {
            "rewriteKeepingTime" => {
                fs::write(&file, cases["after"].as_str().expect("after")).expect("write");
                keep();
            }
            "sameTextKeepingTime" => {
                fs::write(&file, cases["before"].as_str().expect("before")).expect("write");
                keep();
            }
            "privateMode" => fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).expect("mode"),
            "renameAndBack" => {
                fs::rename(&file, root.join("aside")).expect("away");
                fs::rename(root.join("aside"), &file).expect("back");
            }
            other => panic!("unknown act {other}"),
        }
        if case["since"] == "afterAct" {
            pause();
            since = now();
        }
        request.since_ns = since;
        let applied = apply(&request, &["file".to_string()], &mut entries, &mut |_, _| {}).expect("again");
        assert_eq!(applied.changed.contains("file"), case["changed"] == true, "{}", case["name"]);
    }
    fs::remove_dir_all(&scratch).expect("cleanup");
}
'''

R="🩹️apply/🧪️tests/🕰️rewritten/"
add(R+"🔣️.json",'''{
  "before": "alpha",
  "after": "omega",
  "cases": [
    {"name": "a rewrite that sets the modification time back is found", "act": "rewriteKeepingTime", "since": "beforeAct", "changed": true},
    {"name": "a rewrite older than the last observation is not read again", "act": "rewriteKeepingTime", "since": "afterAct", "changed": false},
    {"name": "the same content written again changes nothing", "act": "sameTextKeepingTime", "since": "beforeAct", "changed": false},
    {"name": "a mode change that keeps the execute flag changes nothing", "act": "privateMode", "since": "beforeAct", "changed": false},
    {"name": "a rename away and back changes nothing", "act": "renameAndBack", "since": "beforeAct", "changed": false}
  ]
}
''')
add(R+"🐍️.py",'''"""🔮️ Third-party oracle: performs one act on a file and judges it with `os.stat` and `hashlib`. Usage: <file> <act> <since: beforeAct|afterAct> <other content>"""
import hashlib,os,sys,time

file,act,since_at,after=sys.argv[1:5]
digest=lambda: hashlib.sha256(open(file,"rb").read()).hexdigest()
before,known=os.stat(file),digest()
keep=lambda: os.utime(file,ns=(before.st_atime_ns,before.st_mtime_ns))
time.sleep(0.03); since=time.time_ns(); time.sleep(0.03)
if act=="rewriteKeepingTime": open(file,"w").write(after); keep()
elif act=="sameTextKeepingTime": text=open(file).read(); open(file,"w").write(text); keep()
elif act=="privateMode": os.chmod(file,0o600)
elif act=="renameAndBack": os.rename(file,file+".aside"); os.rename(file+".aside",file)
else: raise SystemExit("unknown act "+act)
if since_at=="afterAct": time.sleep(0.03); since=time.time_ns()
now=os.stat(file)
identity=lambda stat: (stat.st_size,stat.st_mtime_ns,stat.st_ino,bool(stat.st_mode&0o111))
print(since//1_000_000, int(identity(now)==identity(before)), int(now.st_ctime_ns>=since//1_000_000*1_000_000 and digest()!=known), known)
''')
add(R+"🟦️.test.ts",'''import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {snapshotRewrittenV1,snapshotStatV1,snapshotFingerprintV1} from "../../../🟦️.ts";
import shared from "./🔣️.json" with {type:"json"};

const scratch=mkdtempSync(join(tmpdir(),"snapshot-rewritten-"));
afterAll(()=>rmSync(scratch,{recursive:true,force:true}));

test.skipIf(process.platform==="win32").each(shared.cases)("$name",({act,since,changed})=>{
 const file=join(scratch,"file");
 rmSync(file,{force:true});
 writeFileSync(file,shared.before,{mode:0o644});
 const identity=snapshotFingerprintV1(snapshotStatV1(file)!);
 const oracle=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),file,act,since,shared.after],{encoding:"utf8"});
 expect(oracle.status).toBe(0);
 const [sinceMs,sameIdentity,verdict,hash]=oracle.stdout.trim().split(" ");
 expect(sameIdentity).toBe("1");
 expect(snapshotFingerprintV1(snapshotStatV1(file)!)).toBe(identity);
 expect(snapshotRewrittenV1(scratch,"file",hash!,Number(sinceMs))).toBe(changed);
 expect(verdict).toBe(changed?"1":"0");
});
''')

for name,text in texts.items():
    (out/"b"/name).parent.mkdir(parents=True,exist_ok=True); (out/"b"/name).write_text(text)
result=subprocess.run(["git","-c","core.quotepath=off","diff","--no-index","--no-prefix","a","b"],cwd=out,capture_output=True,text=True)
assert result.returncode==1,result.stderr
(folder/"changes.patch").write_text(result.stdout)
shutil.rmtree(out)
print("files",len(texts))
