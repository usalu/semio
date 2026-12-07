"""🐧 Boot a disconnected Linux kernel and assert its public CLI smoke result."""
import atexit,gzip,subprocess,sys,re,json,os,tarfile,tempfile,shutil,time
from pathlib import Path
ticket=Path(__file__).resolve().parent
store=ticket/"🗑️generated"/"linux-guest"
land_status=os.environ.get("SEMIO_GUEST_LAND_STATUS")=="1"
dashboard_human=os.environ.get("SEMIO_GUEST_DASHBOARD_HUMAN")=="1"
dashboard_all=os.environ.get("SEMIO_GUEST_DASHBOARD_ALL") if dashboard_human else None
dashboard_memory=os.environ.get("SEMIO_GUEST_DASHBOARD_MEMORY") if dashboard_human else None
prepare_dashboard=os.environ.get("SEMIO_GUEST_DASHBOARD_PREPARE_ONLY")=="1"
release_checkout=os.environ.get("SEMIO_GUEST_RELEASE_CHECKOUT")=="1"
started=time.monotonic()
if prepare_dashboard:assert dashboard_memory is not None
if dashboard_memory is not None:
    assert dashboard_all is not None or os.environ.get("SEMIO_GUEST_DASHBOARD_JOURNEY"), "measured dashboard cases must be named"
    assert re.fullmatch(r"[1-9][0-9]{0,3}",dashboard_memory)
    assert int(dashboard_memory)<=1024
    if not prepare_dashboard:
        grant=os.environ.get("SEMIO_HOST_CAPACITY_GRANT")
        plan=json.loads(os.environ.get("SEMIO_HOST_CAPACITY_PLAN","{}"))
        assert grant and plan.get("id")==grant, "the measured dashboard VM requires ordinary host admission"
        assert plan["memoryMegabytes"]>=int(dashboard_memory)+256, "host reservation must cover guest memory and virtualizer overhead"
        assert os.environ.get("SEMIO_GUEST_DASHBOARD_BINARY") and os.environ.get("SEMIO_GUEST_DASHBOARD_TEST_LOG"), "name the exact dashboard and journey artifacts"
scratch=Path(tempfile.mkdtemp(prefix="dash-linux-",dir=store)) if dashboard_human else store/"land-status" if land_status else store
if release_checkout:
    scratch=Path(tempfile.mkdtemp(prefix="release-linux-",dir=store))
scratch.mkdir(exist_ok=True)
initrd_path=scratch/"probe-initrd"
stream=tempfile.NamedTemporaryFile(dir=scratch,prefix="layer-",delete=False)
atexit.register(Path(stream.name).unlink,missing_ok=True)
with (store/"initramfs").open("rb") as base:
    shutil.copyfileobj(base,stream,1<<20)
stream.write(bytes((-stream.tell())%4))
layer=gzip.GzipFile(fileobj=stream,mode="wb",filename="",mtime=0,compresslevel=2)
offset=0
def emit(data):
    global offset
    offset+=len(data)
    layer.write(data)
def pad():emit(bytes((-offset)%4))
def file_items(name,size,items,mode,modified=0):
    numbers=(offset+1,mode,0,0,1,modified,size,0,0,0,0,len(name.encode())+1,0)
    emit(b"070701"+"".join(f"{n:08x}" for n in numbers).encode()+name.encode()+b"\0")
    pad()
    start=offset
    for data in items:emit(data)
    assert offset-start==size, name
    pad()
def file(name,data,mode,modified=0):
    file_items(name,len(data),(data,),mode,modified)
def file_stream(name,source,size,mode):
    file_items(name,size,iter(lambda:source.read(1<<20),b""),mode)
fleet_readers=os.environ.get("SEMIO_GUEST_FLEET_READERS")=="1"
unit_worker=os.environ.get("SEMIO_GUEST_UNITS_WORKER_LOG")
capacity_only=os.environ.get("SEMIO_GUEST_CAPACITY")=="1"
probe = Path(os.environ["SEMIO_GUEST_DASHBOARD_PROBE"]) if dashboard_human and "SEMIO_GUEST_DASHBOARD_PROBE" in os.environ else (store/("probe-capacity" if capacity_only else "probe-units" if unit_worker else "probe-fleet-readers" if fleet_readers else "probe-dashboard" if dashboard_human else "probe"))
stage_probe=os.environ.get("SEMIO_GUEST_MCP_STAGE_PROBE")
global_options=os.environ.get("SEMIO_GUEST_MCP_GLOBAL_OPTIONS")
assert not global_options or stage_probe
observer_proof=os.environ.get("SEMIO_GUEST_MCP_OBSERVER")=="1"
assert not observer_proof or global_options
integrated_proof=os.environ.get("SEMIO_GUEST_INTEGRATED_CONTROL_PLANE")=="1"
assert not integrated_proof or observer_proof
fleet_output_proof=os.environ.get("SEMIO_GUEST_FLEET_OUTPUT_PROOF")=="1"
assert not fleet_output_proof or integrated_proof
graph_request_proof=os.environ.get("SEMIO_GUEST_GRAPH_REQUESTS")=="1"
assert not graph_request_proof or integrated_proof
if stage_probe:
    import hashlib
    assert release_checkout and not any((dashboard_human,capacity_only,unit_worker,fleet_readers,land_status))
    probe=Path(stage_probe)
    assert probe.is_file() and not probe.is_symlink()
    probe_bytes=probe.read_bytes()
    assert hashlib.sha256(probe_bytes).hexdigest()==os.environ["SEMIO_GUEST_MCP_STAGE_PROBE_SHA256"]
    file("mcp-stage-only",b"1",0o100644)
else:
    probe_bytes=(scratch/"probe" if land_status else probe).read_bytes()
file("probe",probe_bytes,0o100755)
if unit_worker:
    test=re.search(r"Executable .*? \((.+?)\)",Path(unit_worker).read_text())
    assert test is not None
    file("units-source-tests",Path(test.group(1)).read_bytes(),0o100755)
if len(sys.argv)>1 and not release_checkout:
    file("repo",Path(sys.argv[1]).read_bytes(),0o100755)
if len(sys.argv)>2:file("native-tests",Path(sys.argv[2]).read_bytes(),0o100755)
if len(sys.argv)>3:file("cli-tests",Path(sys.argv[3]).read_bytes(),0o100755)
if len(sys.argv)>4:file("workspace-tests",Path(sys.argv[4]).read_bytes(),0o100755)
repo_root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
def held_source_file(relative):
    seen=repo_root/relative
    assert seen.is_relative_to(repo_root) and seen.resolve(strict=True)==seen and seen.is_file()
    body=seen.read_bytes()
    expected=held_hashes[os.fsencode(relative)]
    assert hashlib.sha256(body).hexdigest()==expected, relative
    return body

if release_checkout:
    import hashlib
    proofs=ticket/"🗑️generated/routes"
    linux=json.loads(Path(os.environ["SEMIO_GUEST_RELEASE_SUBJECT"]).read_bytes())
    repo_root=Path(linux["root"])
    assert json.loads((repo_root/".snapshot.json").read_bytes())["digest"]==linux["cut"]
    assert repo_root.name==linux["cut"][:12] and linux["target"]=="aarch64-unknown-linux-musl"
    held_hashes={}
    rows_digest=hashlib.sha256()
    with (repo_root/".snapshot.rows").open("rb") as rows:
        for line in rows:
            rows_digest.update(line)
            fields=line.rstrip(b"\n").split(b"\t")
            if len(fields)==4 and fields[0]==b"f":
                assert fields[1] not in held_hashes
                held_hashes[fields[1]]=fields[2].decode("ascii")
    assert rows_digest.hexdigest()==linux["cut"]
    binary=Path(sys.argv[1])
    assert not binary.is_symlink() and binary.resolve(strict=True)==Path(linux["binary"])
    candidate=binary.read_bytes()
    assert len(candidate)==linux["bytes"] and hashlib.sha256(candidate).hexdigest()==linux["sha256"]
    file("repo",candidate,0o100755)
    del candidate
    if global_options:
        seal=json.loads(Path(global_options).read_bytes())
        assert seal["receipt"]["digest"]==linux["cut"] and Path(seal["cut"])==repo_root
        port_fixture="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process/mcp-port.json"
        port_bytes=held_source_file(port_fixture)
        port_sha=hashlib.sha256(port_bytes).hexdigest()
        port_vectors=json.loads(port_bytes)
        global_marker=f'SEMIO_LINUX_MCP_GLOBAL_OPTIONS_PASS accepted={len(port_vectors["arguments"])} refused={len(port_vectors["invalidArguments"])} capabilities={",".join(port_vectors["capabilities"])}'
        file("mcp-global-options.json",port_bytes,0o100644)

fixture=repo_root/"🧰️framework/🔨️modules/📁️filesystem/🛡️durability/🔀️rename/🧪️tests/cases.json"
file("rename-cases.json",fixture.read_bytes(),0o100644)
directories=set()
integrated_assets={}
def entry(name,data,mode=0o100644,modified=0):
    if name in integrated_assets:
        assert mode==0o100644 and modified==0 and hashlib.sha256(data).hexdigest()==integrated_assets[name], name
        return
    for parent in reversed(Path(name).parents):
        word=str(parent)
        if word!="." and word not in directories:
            file(word,b"",0o40755);directories.add(word)
    file(name,data,mode,modified)
if integrated_proof:
    build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
    authority="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
    document=json.loads(held_source_file(authority))
    fixture_paths={
        "integrated-release/stage-texts.json":build+"/🚉️land/🎭️stage-run/📖️texts/🔣️.json",
        "integrated-release/placement-cases.json":build+"/🌐️remote-execution/🚀️offload/🛰️remote-operation/🎯️placement/🧪️cases.json",
    }
    for name in (authority,document["language"]["protocol"],document["routing"]["catalogue"],document["implementation"]["version"]["file"],build+"/🔣️policy.json"):
        fixture_paths["work/"+name]=name
    for destination,source in fixture_paths.items():
        asset=held_source_file(source)
        entry(destination,asset)
        integrated_assets[destination]=hashlib.sha256(asset).hexdigest()

if fleet_output_proof:
    owner=build+"/🌐️remote-execution/🚀️offload/🔬️checkout-test"
    vectors=held_source_file(owner+"/🧪️tests/🌊️stream/🔣️.json")
    protocol=held_source_file(owner+"/🌊️stream/🧬️session.json")
    oracle=held_source_file(owner+"/🧪️tests/🌊️stream/🐍️.py")
    subprocess.run([sys.executable,"-c",oracle.decode()], input=vectors,check=True,stdout=subprocess.DEVNULL,timeout=10)
    driver=(ticket/"verify-linux-fleet-stream.mjs").read_bytes()
    witnesses={"fleet-output.mjs":driver,"fleet-output-vectors.json":vectors,"fleet-output-wire.json":protocol}
    if "checkpoint" in json.loads(protocol)["definitions"]["accepted"]["required"]:
        witnesses["fleet-output-checkpoints.json"]=subprocess.run(
            [sys.executable,ticket/"verify-fleet-output-checkpoint.py"],input=vectors,check=True,stdout=subprocess.PIPE,timeout=10).stdout
    for key,body in witnesses.items():
        name="integrated-release/"+key
        entry(name,body)
        integrated_assets[name]=hashlib.sha256(body).hexdigest()
    fleet_output_marker=f'SEMIO_LINUX_NATIVE_FLEET_OUTPUT_PASS vectors={len(json.loads(vectors)["cases"])} invalid=2 live=1'

if graph_request_proof:
    asset="integrated-release/native-graph-route-expectations.json"
    catalogue=held_source_file(build+"/⚙️operations/🔣️catalog.json")
    vectors=held_source_file(build+"/⌨️command/🧭️selection/🧪️tests/native-graph-requests.json")
    import sqlite3
    with sqlite3.connect(":memory:") as cursor:
        rows=cursor.execute("""
            SELECT json_extract(c.value,'$.name'),coalesce(json_extract(c.value,'$.nativeGraphRequests'),'[]'),
                   coalesce(v.value,'[]')
            FROM json_each(?, '$.operations') c LEFT JOIN json_each(?) v ON v.key=json_extract(c.value,'$.name')
        """,(catalogue.decode(),vectors.decode())).fetchall()
    expected={name:json.loads(declared) for name,declared,neutral in rows if declared==neutral}
    assert len(rows)==len(expected) and set(json.loads(vectors))<=set(expected)
    graph_request_marker=f"SEMIO_LINUX_NATIVE_GRAPH_REQUESTS_PASS operations={len(expected)} selected={sum(map(bool,expected.values()))}"
    contents=json.dumps(expected,sort_keys=True,separators=(",",":")).encode()
    entry(asset,contents)
    integrated_assets[asset]=hashlib.sha256(contents).hexdigest()

def fleet_fixture_at(physical,prefix):
    for source in sorted(physical.rglob("*")):
        name=prefix+"/"+str(source.relative_to(physical))
        if source.is_file():entry(name,source.read_bytes(),modified=int(source.stat().st_mtime))
        elif source.is_dir() and name not in directories:entry(name,b"",0o40755);directories.add(name)
if fleet_readers:
    fixture=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/📥️readers/🦀️native/🧪️tests/🔣️.json"
    entry("fleet-readers-fixture.json",fixture.read_bytes())
    physical=ticket/"🗑️generated/native-rates-store"
    assert (physical/"v1/origins/g1-a/ready.json").is_file()
    fleet_fixture_at(physical,"f")
    if os.environ.get("SEMIO_GUEST_BACKLOG")=="1":
        backlog=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🌊️backlog/🧪️tests/🔣️.json"
        entry("fleet-backlog-fixture.json",backlog.read_bytes())
        physical=ticket/"🗑️generated/native-backlog-store"
        assert (physical/"v1/origins/g1-a/head.json").is_file()
        fleet_fixture_at(physical,"b")
    if os.environ.get("SEMIO_GUEST_SEALED")=="1":
        vector=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🌳️drift/🧪️tests/🔣️.json"
        entry("sealed-drift-fixture.json",vector.read_bytes())
    if os.environ.get("SEMIO_GUEST_RECORDS")=="1":
        from zipfile import ZipFile
        entry("guest-records.mjs",(ticket/"🗑️generated/guest-records.mjs").read_bytes())
        with ZipFile(store/"bun-linux.zip") as archive:
            entry("usr/bin/bun",archive.read("bun-linux-aarch64-musl/bun"),0o100755)
        entry("lib/ld-musl-aarch64.so.1",(store/"guest-musl").read_bytes(),0o100755)
        entry("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777)
        for package in ["libstdc++","libgcc"]:
            with tarfile.open(store/(package+".apk"),"r:gz",ignore_zeros=True) as archive:
                for member in archive:
                    if not member.name.startswith("usr/lib/"):continue
                    if member.issym():entry(member.name,member.linkname.encode(),0o120777)
                    elif member.isfile():entry(member.name,archive.extractfile(member).read(),0o100755)
if os.environ.get("SEMIO_GUEST_UPDATE")=="1":
    entry("update-vectors.json",(repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🚦️verbs/🧩️system-verbs/🔄️update/🧪️tests/🔣️.json").read_bytes())
if land_status:
    root="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
    build=root+"📚️library/🏗️build/"
    authority=root+"🚀️launcher/🗂️registry/🔣️.json"
    registry=json.loads((repo_root/authority).read_bytes())
    for name in (authority,registry["language"]["protocol"]):entry("work/"+name,(repo_root/name).read_bytes())
    publication=json.loads((repo_root/(build+"🧬️schema/📣️publication.json")).read_bytes())["properties"]
    policy=json.loads((repo_root/(root+"📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json")).read_bytes())
    image=json.loads((repo_root/"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json").read_bytes())
    custody=json.loads((repo_root/(build+"🕸️graph/🕰️generations/🔐️custody/🧬️schema/🔣️.json")).read_bytes())
    landing=json.loads((repo_root/(build+"🚉️land/🔣️.json")).read_bytes())
    directory=Path("/work")/policy["partitions"][publication["partition"]["const"]]["directory"]/image["definitions"]["ImageProtocol"]["const"]["mountDirectory"]
    entry("land-status",json.dumps({"door":str(directory/"generations"/custody["definitions"]["Policy"]["const"]["directory"]),"locks":landing["locks"]}).encode())
if capacity_only:
    root="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
    process="🧰️framework/🔨️modules/🏃️process/"
    authority=root+"🚀️launcher/🗂️registry/🔣️.json"
    registry=json.loads((repo_root/authority).read_bytes())
    paths=[authority, registry["language"]["protocol"], registry["restart"]["policy"], registry["routing"]["catalogue"],
           root+"📚️library/🏗️build/🔣️policy.json", process+"🏗️build/🌡️host-capacity/🧬️schema/🔣️.json",
           process+"🔒️leases/📋️status/🧬️schema/🔣️.json",process+"🔒️leases/🧭️order/🧬️schema/🔣️.json",
           process+"🔒️leases/🧭️order/🔣️policy.json",process+"🔒️leases/📈️standing/🧬️schema/🔣️.json"]
    for name in paths: entry("work/"+name,(repo_root/name).read_bytes())
    entry("capacity-only",b"1")
if os.environ.get("SEMIO_GUEST_SCHEDULER")=="1":
    base="🧰️framework/🛍️products/🦑️repo/🔨️modules/"
    authority=base+"🚀️launcher/🗂️registry/🔣️.json"; registry=json.loads((repo_root/authority).read_bytes())
    for name in {authority,registry["language"]["protocol"],registry["restart"]["policy"],registry["routing"]["catalogue"],base+"📚️library/🏗️build/🗓️scheduler/🧬️schema/🔣️.json",base+"📚️library/🏗️build/🔣️policy.json","🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧬️schema/🔣️.json"}:
        entry("work/"+name,(repo_root/name).read_bytes())
    entry("scheduler-only",b"1")
if os.environ.get("SEMIO_GUEST_RUNTIME")=="1":
    if os.environ.get("SEMIO_GUEST_LIGHT")=="1":entry("cold-light",b"1")
    if os.environ.get("SEMIO_GUEST_SCRIPT_OPAQUE")=="1":
        cases=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime/🧪️tests"
        for name in ("opaque-tail.json","launch-error.json"):entry(name,(cases/name).read_bytes())
    ns=next((store/"build/aarch64-unknown-linux-musl/debug/build").glob("semio-framework-repo-cli-*/out/ns.rs"))
    docs=[re.sub(r"\\u\{([a-f0-9]+)\}",lambda m:chr(int(m[1],16)),x) for x in re.findall(r'^\("([^"]+)"',ns.read_text(),re.M)]
    authority="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
    registry=json.loads((repo_root/authority).read_bytes())
    for name in set(docs+[authority,registry["language"]["protocol"],registry["restart"]["policy"],registry["routing"]["catalogue"]]):
        entry("work/"+name,(repo_root/name).read_bytes())
    tool_policy="🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json"
    entry("work/"+tool_policy,(repo_root/tool_policy).read_bytes())
    probe="🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧪️tests/🚪️public-process/🟦️.ts"
    entry("work/public-process.test.ts",(repo_root/probe).read_bytes())
    digest=next(r["sha256"] for r in registry["runtimes"]["bun"]["distributions"] if r["platform"]=="linux" and r["arch"]=="arm64" and r["libc"]=="musl")
    entry("fleet/v1/fleet/fetch/"+digest[:2]+"/"+digest,(store/"bun-linux.zip").read_bytes())
    entry("lib/ld-musl-aarch64.so.1",(store/"guest-musl").read_bytes(),0o100755)
    entry("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777)
    missing = os.environ.get("SEMIO_GUEST_MISSING_LIBRARY")=="1"
    if missing:entry("expect-missing-lib",b"1")
    for package in ([] if missing else ["libstdc++","libgcc"]):
        with tarfile.open(store/(package+".apk"),"r:gz",ignore_zeros=True) as archive:
            for member in archive:
                if not member.name.startswith("usr/lib/"):continue
                if member.issym():entry(member.name,member.linkname.encode(),0o120777)
                elif member.isfile():entry(member.name,archive.extractfile(member).read(),0o100755)
    entry("work/p/core/package.json",b'{"name":"@native/cold","type":"module","exports":"./index.js"}')
    entry("work/p/core/index.js",b'export const reply="linux native import"')
    entry("work/run.ts",b'import {reply} from "@native/cold";console.log(JSON.stringify([reply,...process.argv.slice(2)]));')
if os.environ.get("SEMIO_GUEST_DASHBOARD")=="1":
    dash=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
    for manifest in (dash/"🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust/Cargo.toml",dash/"🌀️daemon/📦️packages/🦀️rust/Cargo.toml",dash/"📊️fleet/📦️packages/🦀️rust/Cargo.toml"):
        entry(str(manifest).lstrip("/"),manifest.read_bytes())
    for directory in [dash/"📊️fleet/🧪️tests/🧫️fixtures",dash/"🧪️tests/🧫️fixtures",repo_root/"🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🧪️tests/🧫️fixtures/🏅️golden"]:
        for source in directory.rglob("*"):
            if source.is_file():entry(str(source).lstrip("/"),source.read_bytes())
    laws=dash/"🖥️terminal/🧪️tests/🏛️laws/📦️packages/🦀️rust"
    entry("dashboard-terminal-root",str(laws).encode())
    for source in (dash/"🖥️terminal/🧪️tests").rglob("*.rs"):
        for relative in re.findall(r'"((?:\.\./)+[^"\n]+)"',source.read_text()):
            target=(laws/relative).resolve()
            if target.is_file() and target.is_relative_to(repo_root):
                entry(str(target).lstrip("/"),target.read_bytes())
    reports=ticket/"🗑️generated/linux-guest-dashboard-tests.log"
    binaries=re.findall(r"Executable unittests .*? \((.+?)\)",reports.read_text())
    assert len(binaries)==3
    for target in binaries:
        role=Path(target).name.split("dashboard_")[-1].split("-")[0].removesuffix("_laws")
        file("test-"+role,Path(target).read_bytes(),0o100755)
if dashboard_human:
    import hashlib
    from zipfile import ZipFile
    dashboard_root=repo_root
    dashboard_materials=None
    if source:=os.environ.get("SEMIO_GUEST_DASHBOARD_SOURCE"):
        dashboard_root=Path(source).resolve(strict=True)
        assert dashboard_root.parent==repo_root/".cache/s"
        source_digest=os.environ["SEMIO_GUEST_DASHBOARD_SOURCE_SHA"]
        rows=dashboard_root/".snapshot.rows"
        with rows.open("rb") as stream:
            assert hashlib.file_digest(stream,"sha256").hexdigest()==source_digest
        assert json.loads((dashboard_root/".snapshot.json").read_bytes())["digest"]==source_digest
        dashboard_materials={name: fields[0] for kind,name,*fields in
                             (line.split("\t") for line in rows.read_text().splitlines()) if kind=="f"}
    dash=dashboard_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
    journeys=dash/"🧪️tests/🧭️journeys/📦️packages/🦀️rust"
    def dashboard_asset(source):
        relative=source.relative_to(dashboard_root).as_posix()
        body=source.read_bytes()
        if dashboard_materials is not None:
            assert hashlib.sha256(body).hexdigest()==dashboard_materials[relative]
        entry("proof/"+relative,body)
    for relative in ("package.json","📋️project.json"):
        dashboard_asset(dashboard_root/relative)
    tui_fixtures="🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🧫️fixtures/"
    for relative in ("⌨️input-decoding/🔣️.json","📏️text-width/🪟️console/🔣️.json"):
        dashboard_asset(dashboard_root/(tui_fixtures+relative))
    entry("dashboard-journeys-root",str(Path("/proof")/journeys.relative_to(dashboard_root)).encode())
    dashboard_asset(journeys/"Cargo.toml")
    fixture=dash/"🧪️tests/🧫️fixtures/🧭️journeys"
    bundle=os.environ.get("SEMIO_GUEST_DASHBOARD_FIXTURE_BUNDLE")
    runtime_fixture=fixture/"🏗️workspace/📜️script.ts"
    for source in fixture.rglob("*"):
        if source==runtime_fixture and bundle:
            compiled=Path(bundle).resolve(strict=True)
            assert compiled.is_relative_to(ticket/"🗑️generated") and compiled.is_file(), "caller-owned fixture bundle required"
            entry("proof/"+str(source.relative_to(dashboard_root)),compiled.read_bytes())
        elif source.is_file():dashboard_asset(source)
    report=Path(os.environ.get("SEMIO_GUEST_DASHBOARD_TEST_LOG",ticket/"🗑️generated/dashboard-human-linux-test.log"))
    if dashboard_all is not None:
        assert re.fullmatch(r"[1-9][0-9]{0,2}",dashboard_all)
        entry("dashboard-all-journeys",dashboard_all.encode())
        if skipped:=os.environ.get("SEMIO_GUEST_DASHBOARD_SKIP"):
            assert re.fullmatch(r"[a-z][a-z0-9_]*",skipped)
            entry("dashboard-skipped-journey",skipped.encode())
    if os.environ.get("SEMIO_GUEST_DASHBOARD_STALE_GO")=="1":
        entry("dashboard-stale-go",b"1")
    if not dashboard_all and (selected:=os.environ.get("SEMIO_GUEST_DASHBOARD_JOURNEY")):
        assert re.fullmatch(r"[a-z][a-z0-9_]*",selected)
        entry("dashboard-selected-journey",selected.encode())
    elif not dashboard_all and os.environ.get("SEMIO_GUEST_DASHBOARD_FILTER")=="1":entry("dashboard-selected-journey",b"a_custom_filter_selects_the_right_task_and_fleet_origin_in_both_languages")
    test=re.search(r"Executable .*? \((.+?)\)",report.read_text())
    assert test is not None
    driver_bytes=Path(test.group(1)).read_bytes()
    if expected:=os.environ.get("SEMIO_GUEST_DASHBOARD_DRIVER_SHA"):
        assert hashlib.sha256(driver_bytes).hexdigest()==expected
    file("dash-journeys",driver_bytes,0o100755)
    if load_report:=os.environ.get("SEMIO_GUEST_DASHBOARD_LOAD_LOG"):
        load=re.search(r"Executable .*? \((.+?)\)",Path(load_report).read_text())
        assert load is not None
        file("dash-load",Path(load.group(1)).read_bytes(),0o100755)
    binary=Path(os.environ.get("SEMIO_GUEST_DASHBOARD_BINARY",store/"build/aarch64-unknown-linux-musl/debug/semio"))
    executable_bytes=binary.read_bytes()
    if expected:=os.environ.get("SEMIO_GUEST_DASHBOARD_BINARY_SHA"):
        assert hashlib.sha256(executable_bytes).hexdigest()==expected
    file("semio",executable_bytes,0o100755)
    if dashboard_memory is not None:
        entry("dashboard-measure-memory",b"1")
        if not prepare_dashboard:
            import hashlib
            print("dashboard sha256",hashlib.sha256(executable_bytes).hexdigest(),
                  "journey driver sha256",hashlib.sha256(driver_bytes).hexdigest(),flush=True)
    del driver_bytes,executable_bytes
    if repo_binary:=os.environ.get("SEMIO_GUEST_DASHBOARD_REPO"):
        import hashlib
        cli=Path(repo_binary).resolve(strict=True)
        assert cli.is_relative_to(ticket/"🗑️generated") and cli.is_file(), "caller-owned Linux Repo binary required"
        with cli.open("rb") as payload:
            digest=hashlib.file_digest(payload,"sha256").hexdigest();payload.seek(0)
            file_stream("usr/bin/repo",payload,cli.stat().st_size,0o100755)
        print("dashboard Repo sha256",digest,flush=True)
        prefix=dash.parent
        registry=prefix/"🚀️launcher/🗂️registry/🔣️.json"
        policy=prefix/"📚️library/🏗️build/🔬️test-file"
        suite_schema=dashboard_root/"🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json"
        for law in [registry,dashboard_root/json.loads(registry.read_bytes())["language"]["protocol"],suite_schema,
                    *(policy/name for name in ("🔣️.json","🧬️schema/🔣️.json","📖️texts/🔣️.json")),
                    *(dashboard_root/row["table"] for row in json.loads((policy/"🔣️.json").read_bytes())["tables"])]:
            dashboard_asset(law)
if observer_proof:
    observer_driver=(ticket/"verify-mcp-activity-headless.ts").read_bytes()
    observer_fixture="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🧭️journeys/🔣️.json"
    observer_bytes=held_source_file(observer_fixture)
    observer_sha=hashlib.sha256(observer_bytes).hexdigest()
    entry("observer/verify-mcp-activity-headless.ts",observer_driver)
    observer_held=os.environ.get("SEMIO_GUEST_MCP_HELD")=="1"
    if observer_held:
        entry("observer/held",b"1")
        session_authority="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
        session_registry=held_source_file(session_authority)
        observer_authority={}
        session_language=json.loads(session_registry)["language"]["protocol"]
        planning="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/"
        suite="🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json"
        source_policy=held_source_file(planning+"🔣️.json")
        materials={session_authority:session_registry,planning+"🔣️.json":source_policy}
        for name in [session_language,suite,planning+"🧬️schema/🔣️.json",planning+"📖️texts/🔣️.json",
                     *(row["table"] for row in json.loads(source_policy)["tables"])]:
            materials[name]=held_source_file(name)
        for name,material in materials.items():
            destination="observer/authority/"+name
            observer_authority[destination]=hashlib.sha256(material).hexdigest()
            entry(destination,material)
    entry("observer/"+observer_fixture,observer_bytes)
    authority="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
    authority_bytes=held_source_file(authority)
    distribution=json.loads(authority_bytes)["runtimes"]["bun"]["distributions"]
    info=next(row for row in distribution if row["platform"]=="linux" and row["arch"]=="arm64" and row["libc"]=="musl")
    with (store/"bun-linux.zip").open("rb") as archive:
        assert hashlib.file_digest(archive,"sha256").hexdigest()==info["sha256"]
if dashboard_human or observer_proof:
    from zipfile import ZipFile
    with ZipFile(store/"bun-linux.zip") as archive:
        member=archive.getinfo("bun-linux-aarch64-musl/bun")
        if dashboard_memory is None:
            entry("usr/bin/bun",archive.read(member),0o100755)
        else:
            entry("usr/bin",b"",0o40755)
            directories.add("usr/bin")
            with archive.open(member) as bun:
                file_stream("usr/bin/bun",bun,member.file_size,0o100755)
    entry("usr/bin/kill",b"/bin/busybox",0o120777)
    entry("usr/bin/stty",b"/bin/busybox",0o120777)
    entry("lib/ld-musl-aarch64.so.1",(store/"guest-musl").read_bytes(),0o100755)
    entry("usr/lib/libc.musl-aarch64.so.1",b"/lib/ld-musl-aarch64.so.1",0o120777)
    for package in ["libstdc++","libgcc"]:
        with tarfile.open(store/(package+".apk"),"r:gz",ignore_zeros=True) as archive:
            for member in archive:
                if not member.name.startswith("usr/lib/"):continue
                if member.issym():entry(member.name,member.linkname.encode(),0o120777)
                elif member.isfile():entry(member.name,archive.extractfile(member).read(),0o100755)
if os.environ.get("SEMIO_GUEST_OCI")=="1":
    authority="🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json"
    registry=json.loads((repo_root/authority).read_bytes())
    for name in (authority,registry["language"]["protocol"],registry["restart"]["policy"],registry["routing"]["catalogue"],registry["implementation"]["version"]["file"]):
        entry("oci-root/workspaces/semio/"+name,(repo_root/name).read_bytes())
    if os.environ.get("SEMIO_GUEST_APT")=="1":
        mirror=ticket/"🗑️generated/devcontainer-apt"
        assert (mirror/"packages.txt").is_file()
        for source in mirror.rglob("*"):
            if source.is_file(): entry("oci-root/mirror/"+str(source.relative_to(mirror)),source.read_bytes())
    if os.environ.get("SEMIO_GUEST_INSTALL")=="1":
        base=ticket/"🗑️generated/devcontainer-base"
        entry("oci-root/usr/local/bin/node",(base/"node").read_bytes(),0o100755)
        folder=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation")
        release_schema=folder.parent/"🔨️build/📦️release/🔣️.json"
        schema=json.loads((repo_root/release_schema).read_bytes())
        receipt_name=schema["definitions"]["publication"]["const"]["filename"]
        if not release_checkout:
            raise ValueError("Use a held Linux release subject for installation")
        release_folder=Path(os.environ.get("SEMIO_GUEST_OCI_RELEASE",Path(sys.argv[1]).parent))
        receipt_path=release_folder/receipt_name
        if receipt_path.is_symlink() or not receipt_path.is_file():
            raise ValueError(f"Linux installation requires the producer's release receipt beside the binary: {receipt_path}")
        release_bytes=receipt_path.read_bytes()
        receipt=json.loads(release_bytes)
        frontend=release_folder/"repo"
        assert frontend.is_file() and not frontend.is_symlink()
        with frontend.open("rb") as binary:
            header=binary.read(20)
            assert header.startswith(b"\x7fELF\x02\x01") and int.from_bytes(header[18:20],"little")==183
            binary.seek(0)
            assert receipt["source"]==linux["cut"] and receipt["binary"]=={"name":"repo","bytes":frontend.stat().st_size,"sha256":hashlib.file_digest(binary,"sha256").hexdigest()}
        entry("oci-root/usr/local/bin/repo",frontend.read_bytes(),0o100755)
        entry("oci-root/usr/local/bin/"+receipt_name,release_bytes)
        entry("oci-root/workspaces/semio/"+str(release_schema),(repo_root/release_schema).read_bytes())
        for component in ("✅️verification/🟨️.mjs","🧬️schema/🧬️generation.json","🧬️schema/🔣️.json"):
            entry("oci-root/workspaces/semio/"+str(folder/component),(repo_root/folder/component).read_bytes())
    entry("runc",(ticket/"🗑️generated/devcontainer-base/runc").read_bytes(),0o100755)
file("TRAILER!!!",b"",0)
layer.close()
if os.environ.get("SEMIO_GUEST_OCI")=="1":
    stream.write(bytes((-stream.tell())%4))
    with (ticket/"🗑️generated/devcontainer-base/rootfs.cpio.gz").open("rb") as root_layer:
        shutil.copyfileobj(root_layer,stream,1<<20)
stream.close()
os.replace(stream.name,initrd_path)
if prepare_dashboard:
    print(initrd_path,flush=True)
    sys.exit(0)
log=scratch/"serial.log"
print("guest serial",log,flush=True)
log.write_bytes(b"")
memory=dashboard_memory or ("3072" if os.environ.get("SEMIO_GUEST_OCI")=="1" else "768" if capacity_only else "1024" if dashboard_all else "1536")
command=[store/"vfkit","--cpus","2","--memory",memory,"--kernel",store/"Image","--initrd",scratch/"probe-initrd","--kernel-cmdline","console=hvc0 rdinit=/probe panic=-1","--device","virtio-serial,logFilePath="+str(log)]
if os.environ.get("SEMIO_GUEST_OCI")=="1":command.extend(["--device","virtio-rng"])
with (scratch/"virtualizer.log").open("wb") as out:
    result=subprocess.run(command,cwd=scratch,stdout=out,stderr=subprocess.STDOUT,timeout=330 if dashboard_human and dashboard_all else 145)
serial=log.read_text(errors="replace")
if dashboard_memory is not None:
    import resource
    print("virtualizer max resident bytes",resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
print("virtualizer status",result.returncode)
print("\n".join(serial.splitlines()[-12:]))
if result.returncode:print((scratch/"virtualizer.log").read_text()[-1500:])

def verify_serial():
    assert result.returncode==0
    expected="SEMIO_LINUX_PASS" if len(sys.argv)>1 else "SEMIO_LINUX_BOOT"
    if dashboard_human:expected="SEMIO_LINUX_DASHBOARD_HUMAN_PASS"
    if dashboard_memory is not None:
        assert re.search(r"SEMIO_DASHBOARD_MEMORY total_kib=[0-9]+ min_available_kib=[1-9][0-9]* oom_kills=0",serial), "guest resource witness required"
        assert "Out of memory:" not in serial and "Killed process" not in serial
    if fleet_readers:expected="SEMIO_LINUX_FLEET_READERS_PASS"
    if unit_worker:expected="SEMIO_LINUX_UNITS_INVENTORY_PASS"
    if land_status:expected="SEMIO_LINUX_LAND_STATUS_PASS"
    if capacity_only:expected="SEMIO_LINUX_NATIVE_CAPACITY_PASS"
    assert expected in serial
    if os.environ.get("SEMIO_GUEST_BACKLOG")=="1":assert "SEMIO_LINUX_FLEET_BACKLOG_PASS" in serial
    if os.environ.get("SEMIO_GUEST_SEALED")=="1":assert "SEMIO_LINUX_SEALED_DRIFT_PASS" in serial
    if os.environ.get("SEMIO_GUEST_RECORDS")=="1":assert "SEMIO_LINUX_BOUNDED_RECORDS_PASS" in serial

    assert "Initramfs unpacking failed" not in serial
    if os.environ.get("SEMIO_GUEST_RUNTIME")=="1":assert ("SEMIO_LINUX_PROBE_REFUSAL" if os.environ.get("SEMIO_GUEST_MISSING_LIBRARY")=="1" else "SEMIO_LINUX_COLD_RUNTIME_PASS") in serial

    if os.environ.get("SEMIO_GUEST_DASHBOARD")=="1":assert serial.count("SEMIO_LINUX_DASHBOARD_PASS")==3

    if os.environ.get("SEMIO_GUEST_RUNTIME")=="1" and os.environ.get("SEMIO_GUEST_MISSING_LIBRARY")!="1":
        assert ("SEMIO_LINUX_SCRIPT_OPAQUE_PASS" if os.environ.get("SEMIO_GUEST_SCRIPT_OPAQUE")=="1" else "SEMIO_LINUX_PUBLIC_PROCESS_PASS") in serial
    if os.environ.get("SEMIO_GUEST_LIMITS")=="1":assert "SEMIO_LINUX_LIMITS_INVENTORY_PASS" in serial

    if os.environ.get("SEMIO_GUEST_OCI")=="1":
        assert "SEMIO_DEVCONTAINER_PASS" in serial
        declared=registry["implementation"]["version"]
        expected=json.loads((repo_root/declared["file"]).read_bytes())[declared["key"]]
        message=registry["messages"]["versionImplementation"]["en"].format(version=expected,source=declared["file"])
        assert message in serial and "version unreadable" not in serial


    if os.environ.get("SEMIO_GUEST_INSTALL")=="1":assert "SEMIO_DEVCONTAINER_INSTALL_PASS" in serial

    if os.environ.get("SEMIO_GUEST_LIGHT")=="1":assert ("SEMIO_COLD_LIGHT_REFUSAL" if os.environ.get("SEMIO_GUEST_MISSING_LIBRARY")=="1" else "SEMIO_COLD_LIGHT_PASS") in serial

    if os.environ.get("SEMIO_GUEST_SCHEDULER")=="1":assert "SEMIO_NATIVE_FLEET_SCHEDULER_PASS" in serial

    if os.environ.get("SEMIO_GUEST_APT")=="1":assert "SEMIO_DEVCONTAINER_APT_PASS" in serial

    if os.environ.get("SEMIO_GUEST_UPDATE")=="1":assert "SEMIO_UPDATE_LINUX_PASS" in serial
    if stage_probe:assert "SEMIO_LINUX_MCP_STAGE_PASS stage_lock stage_cargo" in serial
    if global_options:assert global_marker in serial and "SEMIO_LINUX_MCP_GLOBAL_TASKS_PASS" in serial
    if observer_proof:
        assert "SEMIO_LINUX_MCP_JSON_ROOTS_PASS disclosed refused-changed reconfirmed" in serial
        assert "SEMIO_LINUX_MCP_OBSERVER_PASS" in serial
    if integrated_proof:
        assert "SEMIO_LINUX_NATIVE_STAGE_LOCK_PASS en de" in serial
        assert "SEMIO_LINUX_NATIVE_MCP_BENCH_PASS " in serial
        assert "SEMIO_LINUX_NATIVE_CACHE_LOCAL_PASS entries=1 bytes=5" in serial
        placement=json.loads(held_source_file(fixture_paths["integrated-release/placement-cases.json"]))
        assert f"SEMIO_LINUX_NATIVE_FLEET_PLACEMENT_PASS vectors={len(placement)}" in serial
    if fleet_output_proof:assert fleet_output_marker in serial
    if graph_request_proof:assert graph_request_marker in serial
    assert not any(line.startswith(("SEMIO_LINUX_GROUP_FAIL ", "SEMIO_LINUX_FAIL ", "SEMIO_LINUX_TIMEOUT")) for line in serial.splitlines()), "guest reported a failed group"

verification_error=None
try:
    verify_serial()
except AssertionError as error:
    verification_error=error
if release_checkout:
    with log.open("rb") as observed:
        serial_digest=hashlib.file_digest(observed,"sha256").hexdigest()
    markers=[line for line in serial.splitlines() if line.startswith("SEMIO_") and "_PASS" in line]
    failures=[line for line in serial.splitlines() if line.startswith(("SEMIO_LINUX_GROUP_FAIL ", "SEMIO_LINUX_FAIL ", "SEMIO_LINUX_TIMEOUT"))]
    if verification_error is not None and not failures:
        failures.append(str(verification_error) or "host marker assertion failed")
    witness=dict(source=linux["cut"],binary=linux["sha256"],target=linux["target"],serial=str(log),
        serialSha256=serial_digest,exit=result.returncode or int(verification_error is not None),virtualizerExit=result.returncode,
        failures=failures,elapsedMs=round((time.monotonic()-started)*1000),markers=markers)
    if stage_probe:witness["mcpStageProbeSha256"]=os.environ["SEMIO_GUEST_MCP_STAGE_PROBE_SHA256"]
    if global_options:witness["mcpGlobalOptionsCorpusSha256"]=port_sha
    if observer_proof:
        witness.update(mcpObserverFixtureSha256=observer_sha,mcpObserverDriverSha256=hashlib.sha256(observer_driver).hexdigest())
        if observer_held:
            witness["mcpObserverHeld"]=True
            witness["mcpObserverAuthority"]=observer_authority
    if integrated_proof:witness["integratedAssets"]=integrated_assets
    review=scratch/"qualification.json"
    review.write_text(json.dumps(witness))
    print("guest receipt",review,flush=True)
if verification_error is not None:
    raise verification_error
