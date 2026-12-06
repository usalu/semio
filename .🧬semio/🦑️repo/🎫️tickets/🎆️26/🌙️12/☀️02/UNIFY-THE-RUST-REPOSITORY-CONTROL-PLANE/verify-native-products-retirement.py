"""🧹 Check native Products retirement against real SQLite and independent Python filesystem state."""
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).resolve().parent
repo = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
build = repo / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
lease = repo / "🧰️framework/🔨️modules/🏃️process/🔒️leases/🧬️schema/📜️ticket.json"
rules = json.loads(lease.read_bytes())["definitions"]["RetirementPolicy"]["properties"]
budget = json.loads((build / "⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json").read_bytes())["partitions"]
wire = json.loads((build / "🏗️build/🕸️graph/🔍️projection/📡️worker/🔣️.json").read_bytes())
engine = build / "🏗️build/🔧️tools/🐙️semio"
policy = json.loads((engine / "🧬️schema/🔣️.json").read_bytes())["definitions"]["Policy"]["const"]
contract = json.loads((engine / "🗄️store/🗑️reset/retirement.json").read_bytes())["definitions"]["Policy"]["const"]
cases = {row["name"]:row for row in json.loads(
    (engine / "🗄️store/🗑️reset/🧪️tests/retirement.json").read_bytes()
)["cases"]}
gate = Path(sys.argv[1]).resolve(strict=True)
checkpoint = "--checkpoint" in sys.argv[3:]
if not checkpoint:
    cases = {name:row for name,row in cases.items() if not row.get("privateCheckpoint")}
expected_count = len(cases)
command = [gate, wire["definitions"]["Worker"]["const"]["argument"]]
def identity(path):
    stamp = path.lstat()
    return f"{stamp.st_dev}:{stamp.st_ino}"

with tempfile.TemporaryDirectory(prefix="products-retirement-",dir=Path(sys.argv[2])) as private:
    root = Path(private).resolve()
    image = root / budget["products"]["directory"]
    mount = image/"m"
    action = mount/policy["ledgerDirectory"]
    leaves = [action/"ac/00/a",action/"cas/99/b"]
    protected = action/"locks/keep"
    for file in [*leaves, protected]:
        file.parent.mkdir(parents=True,exist_ok=True)
        file.write_text("unchanged\n")
    backing = image/"fixed.dir"
    receipt = image/"image.json"
    backing.write_bytes(b"fixture backing")
    receipt.write_bytes(b'{"physical-test":1}\n')
    namespace = root/budget["leases"]["directory"]/"m/data"
    namespace.mkdir(parents=True)
    resource = f"native-fixed-image:{image}"
    database = namespace/(hashlib.sha256(resource.encode()).hexdigest()+".sqlite")
    def capture(file):
        stamp = file.lstat()
        return dict(path=file.relative_to(action).as_posix(),parentIdentity=identity(file.parent),
                    identity=identity(file),mode=stamp.st_mode,bytes=str(stamp.st_size),
                    modified=str(stamp.st_mtime_ns),changed=str(stamp.st_ctime_ns))
    def request():
        return dict(version=contract["version"],operation=contract["operation"],workspace=str(root),
                    namespace=str(namespace),image=str(image),backing=str(backing),
                    rootIdentity=identity(mount),backingIdentity=identity(backing),
                    backingBytes=str(backing.stat().st_size),leaseIdentity=identity(database),
                    receiptSha256=hashlib.sha256(receipt.read_bytes()).hexdigest(),
                    rows=list(map(capture, leaves)))
    def raw(case, command_input, extra_env=None):
        expected=cases.pop(case)
        status=expected["status"]
        expected_stdout=json.dumps({"version":1,"retired":expected["retired"]},separators=(",",":"))+"\n" if status==0 else ""
        run = subprocess.run(command, input=json.dumps(command_input),text=True,
                             cwd=root,capture_output=True,timeout=12,env={**os.environ,**(extra_env or {})})
        assert (run.returncode,run.stdout,run.stderr)==(status,expected_stdout,""),(case,run)
    def refusal(case, command_input):
        before = {file:file.read_bytes() for file in [*leaves,protected]}
        raw(case,command_input)
        assert before=={file:file.read_bytes() for file in before},case

    with sqlite3.connect(database,isolation_level=None) as conn:
        conn.execute(f'PRAGMA application_id={rules["applicationId"]["const"]}')
        conn.execute(rules["tableSql"]["const"])
        conn.execute("INSERT INTO semio_resource_lease VALUES(1,1,?)",[resource])
        refusal("idle",request())
        for mode in ("BEGIN", "BEGIN IMMEDIATE"):
            conn.execute(mode)
            conn.execute("SELECT * FROM semio_resource_lease").fetchall()
            refusal(mode,request())
            conn.execute("ROLLBACK")
        lock_code="import sqlite3,sys; c=sqlite3.connect(sys.argv[1],isolation_level=None); c.execute('BEGIN EXCLUSIVE'); print('ready',flush=True); sys.stdin.read()"
        with subprocess.Popen([sys.executable,"-c",lock_code,database],text=True,stdin=subprocess.PIPE,
                              stdout=subprocess.PIPE) as other:
            try:
                assert other.stdout.readline()=="ready\n"
                refusal("exclusive sibling",request())
            finally:
                other.stdin.close()
                assert other.wait(timeout=5)==0
        conn.execute("BEGIN EXCLUSIVE")
        admitted = request()
        cache=root/".cache"
        moved=root/"moved-cache"
        cache.rename(moved)
        cache.symlink_to(moved,target_is_directory=True)
        try:
            refusal("linked cache ancestor with original exclusive transaction",admitted)
        finally:
            cache.unlink()
            moved.rename(cache)
        refusal("wrong lease identity",{**request(),"leaseIdentity":"0:0"})
        refusal("missing scope fields",{key:value for key,value in request().items() if key!="leaseIdentity"})
        refusal("wrong receipt",{**request(),"receiptSha256":"a"*64})
        refusal("wrong mount",{**request(),"rootIdentity":"0:0"})
        refusal("wrong backing",{**request(),"backingIdentity":"0:0"})
        refusal("unowned lock",{**request(),"rows":[capture(protected)]})
        wrong = request()
        wrong["rows"][1]["parentIdentity"]="0:0"
        refusal("changed parent before accepting any effect",wrong)
        prior = request()
        st = leaves[1].stat()
        leaves[1].write_text("different\n")
        os.utime(leaves[1], ns=(st.st_atime_ns,st.st_mtime_ns))
        refusal("physical content with restored mtime",prior)
        case=request()
        raw("actual exclusive Original",case)
        assert all(not file.exists() for file in leaves)
        assert protected.read_text()=="unchanged\n"
        assert receipt.read_bytes()==b'{"physical-test":1}\n'
        if checkpoint:
            for file in leaves:
                file.write_bytes(b"restore")
            raw("cancel after one effect",request(),{"SEMIO_TEST_STOP_AFTER_FIRST_RETIRE":str(leaves[0])})
            assert not leaves[0].exists() and leaves[1].read_bytes()==b"restore"
            remaining=dict(case, rows=[capture(leaves[1])])
            raw("retry the one remaining effect",remaining)
            assert all(not file.exists() for file in leaves) and protected.read_text()=="unchanged\n"
        conn.execute("ROLLBACK")
    assert not cases, cases
    print(f"{expected_count} independent physical Products cases passed")
