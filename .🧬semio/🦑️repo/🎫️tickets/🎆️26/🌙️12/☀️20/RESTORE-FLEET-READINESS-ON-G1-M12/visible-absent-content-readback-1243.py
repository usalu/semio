"""🧾 Verify the exact staged object bytes for observed working deletions."""
import hashlib,json,os,runpy,signal,subprocess,sys,tempfile,threading
from pathlib import Path

ticket=Path(sys.argv[1])
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
scratch=ticket/"🗑️generated"
raw=source["pinned"](scratch/"visible-absent-index-1242.json","4b96fb01efcf18247847cdb310c853d263d602741655b03365203fb1b49d2970")
oids=sorted(row["oid"] for row in json.loads(raw)["pathsWithStagedEvidence"])
if len(oids)!=2042 or len(set(oids))!=2042:
    raise ValueError("unexpected private Git object query")
vault=source["VAULT"]
environment={k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
environment["GIT_OBJECT_DIRECTORY"]=str(vault/"g1-m12-20261227-private-checkpoint-packs-1212/objects")
environment["GIT_ALTERNATE_OBJECT_DIRECTORIES"]=str(vault/"g1-m12-20261227-local-git-pack-supplement-1225/objects")
environment["GIT_NO_LAZY_FETCH"]="1"
command=["repo","tools","exec","--light","git","--","--no-replace-objects","cat-file","--batch"]
results=[]
total=0
with tempfile.TemporaryFile(dir=scratch) as queries:
    queries.write(("".join(oid+"\n" for oid in oids)).encode())
    queries.seek(0)
    with subprocess.Popen(command,stdin=queries,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,env=environment,start_new_session=True) as process:
        def cancel():
            """⏳ Cancel only the process group created for this bounded read."""
            try:
                os.killpg(process.pid,signal.SIGKILL)
            except ProcessLookupError:
                pass
        timer=threading.Timer(40,cancel)
        timer.start()
        try:
            for oid in oids:
                fields=process.stdout.readline(128).split()
                if len(fields)!=3 or fields[:2]!=[oid.encode(),b"blob"] or not fields[2].isdigit():
                    raise ValueError("unexpected Git object envelope")
                size=int(fields[2])
                total+=size
                if size>14*1024**2 or total>38870058:
                    raise ValueError("object stream exceeded the pinned size budget")
                sha1=hashlib.sha1(b"blob "+fields[2]+b"\0")
                sha256=hashlib.sha256()
                remaining=size
                while remaining:
                    data=process.stdout.read(min(65536,remaining))
                    if not data:
                        raise ValueError("truncated object content")
                    sha1.update(data)
                    sha256.update(data)
                    remaining-=len(data)
                if process.stdout.read(1)!=b"\n" or sha1.hexdigest()!=oid:
                    raise ValueError("object bytes do not match their staged object name")
                results.append({"oid":oid,"bytes":size,"sha256":sha256.hexdigest()})
            if process.stdout.read(1) or process.wait()!=0 or total!=38870058:
                raise ValueError("private Git object stream differs from the preflight")
        except BaseException:
            cancel()
            raise
        finally:
            timer.cancel()
result={"objects":len(results),"verifiedBytes":total,"details":results}
out=scratch/"visible-absent-content-readback-1243.json"
with out.open("x") as f:
    json.dump(result,f)
print(json.dumps({"objects":len(results),"verifiedBytes":total,"sha256":hashlib.sha256(out.read_bytes()).hexdigest()}))
