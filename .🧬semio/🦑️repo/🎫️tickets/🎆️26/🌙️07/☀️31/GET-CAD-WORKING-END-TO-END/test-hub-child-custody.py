"""🧪️ Exercise exact Hub scheduler receipt custody without arming a watcher."""
import hashlib,json,runpy,shutil,sqlite3,subprocess,sys
from pathlib import Path

HERE=Path(__file__).resolve().parent
sys.path.insert(0,str(HERE))
api=runpy.run_path(str(HERE/"hub-child-custody.py"));g=api["verify_receipt"].__globals__
out=HERE/"🗑️generated"/"hub-child-custody-test"
if out.exists():raise RuntimeError("test directory exists")
out.mkdir(parents=True)
try:
    g["OUT"]=out;g["ARM"]=out/"arm.json";g["JOURNAL"]=out/"events.jsonl"
    job="12345678-1234-1234-1234-123456789abc";key="run os-hub-ts:two-client-e2e#123456abcdef@1234567890abcdef"
    chain=[{"pid":100,"ppid":32544,"start":"request birth","command":"launcher "+api["COMMAND_TEXT"]},{"pid":32544,"ppid":32485,"start":"observer birth","command":"python watch-hub-queue-timeout.py"},{"pid":32485,"ppid":1,"start":"wrapper birth","command":"wrapper"}]
    lookup={row["pid"]:row for row in chain}
    event={"type":"submitted","at":101,"jobId":job,"request":{"id":job,"key":key,"workspace":str(api["ROOT"]),"process":{"pid":100,"start":"request birth"}}}
    match=api["match_event"](event,"observer birth","wrapper birth",lookup.__getitem__)
    assert match["jobId"]==job and match["lineage"]==chain
    for mutate in (lambda e:e["request"]["process"].update(start="wrong"),lambda e:e["request"].update(id="wrong"),lambda e:e["request"].update(workspace="wrong")):
        bad=json.loads(json.dumps(event));mutate(bad)
        try:api["match_event"](bad,"observer birth","wrapper birth",lookup.__getitem__)
        except (ValueError,KeyError):pass
        else:raise AssertionError("forged event accepted")
    row={"n":11,"e":event};line=(json.dumps(row,separators=(",",":"))+"\n").encode();g["JOURNAL"].write_bytes(line)
    arm={"version":1,"atMs":100,"running":[],"queued":[]};armbytes=json.dumps(arm).encode();g["ARM"].write_bytes(armbytes)
    (out/(api["LABEL"]+"-watch.log")).write_text(api["START"]+"\n")
    digest=lambda x:hashlib.sha256(x).hexdigest()
    canonical=json.dumps(event,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode()
    receipt={"version":1,"observer":chain[-2],"wrapper":chain[-1],"checkpoint":8,"baselineSequence":10,"finalSequence":11,"journalSha256":digest(line),"armSha256":digest(armbytes),"phaseStart":api["START"],"jobId":job,"ticket":job,"key":key,"lineage":chain,"submit":{"sequence":11,"event":event,"eventSha256":digest(canonical)}}
    path=out/"receipt.json";path.write_text(json.dumps(receipt))
    schema=HERE/"hub-child-custody-schema.json"
    subprocess.run(["repo","tools","exec","--light","node","--","-e","const fs=require('fs'),Ajv=require('ajv');const v=new Ajv({strict:true,allErrors:true}).compile(JSON.parse(fs.readFileSync(process.argv[1])));if(!v(JSON.parse(fs.readFileSync(process.argv[2]))))throw Error(JSON.stringify(v.errors))",str(schema),str(path)],check=True)
    assert api["verify_receipt"](path)["jobId"]==job
    g["JOURNAL"].write_bytes(line+line)
    try:api["verify_receipt"](path)
    except ValueError:pass
    else:raise AssertionError("tampered journal accepted")
    for journal in (b'{"n":12,"e":{}}\n',b'{"n":11,"e":{}}\n{"n":11,"e":{}}\n'):
        try:api["events_after"](journal,10)
        except ValueError:pass
        else:raise AssertionError("journal gap or duplicate accepted")
    print("receipt verifier, ancestry, forged identities and journal laws passed")
    vectors = HERE / "hub-child-reanchor-vectors.json"
    validator = "const fs=require('fs'),Ajv=require('ajv');const [s,d]=process.argv.slice(1).map(p=>JSON.parse(fs.readFileSync(p)));const v=new Ajv({strict:true}).compile(s);if(!v(d))throw Error(JSON.stringify(v.errors))"
    subprocess.run(["repo", "tools", "exec", "--light", "node", "--", "-e", validator,
                    str(HERE / "hub-child-reanchor-vectors.schema.json"), str(vectors)], check=True)
    with sqlite3.connect(":memory:") as oracle:
        for case in json.loads(vectors.read_text()):
            args = [case[key] for key in ("checkpoint", "cursor", "before", "after", "seen")]
            answer, = oracle.execute(
                """select case when (?3 and not ?4) or (?5 and not ?3) then 'refuse'
                when not (?3 or ?4) then 'reanchor' when ?1>?2 then 'refuse' else 'follow' end""", args
            ).fetchone()
            assert answer == case["expected"], case["id"]
            try:
                mode = api["capture_mode"](*args)
            except ValueError:
                mode = "refuse"
            assert mode == answer, case["id"]
    assert api["events_after"](b'{"n":11,', 10) == (10, [])
    print("pre-dispatch compaction reanchor and phase continuity laws passed")
finally:shutil.rmtree(out)
