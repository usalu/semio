"""🐧 Boot a disconnected Linux kernel and assert its public CLI smoke result."""
import gzip,subprocess,sys,re,json,os,tarfile,tempfile,shutil
from pathlib import Path
ticket=Path(__file__).resolve().parent
store=ticket/"🗑️generated"/"linux-guest"
land_status=os.environ.get("SEMIO_GUEST_LAND_STATUS")=="1"
dashboard_human=os.environ.get("SEMIO_GUEST_DASHBOARD_HUMAN")=="1"
dashboard_all=os.environ.get("SEMIO_GUEST_DASHBOARD_ALL") if dashboard_human else None
dashboard_memory=os.environ.get("SEMIO_GUEST_DASHBOARD_MEMORY") if dashboard_human else None
prepare_dashboard=os.environ.get("SEMIO_GUEST_DASHBOARD_PREPARE_ONLY")=="1"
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
if os.environ.get("SEMIO_GUEST_RELEASE_CHECKOUT")=="1":
    scratch=Path(tempfile.mkdtemp(prefix="release-linux-",dir=store))
scratch.mkdir(exist_ok=True)
output=bytearray()
initrd_path=scratch/"probe-initrd"
layer=None
stream=None
if dashboard_memory is not None:
    stream=initrd_path.open("wb")
    with (store/"initramfs").open("rb") as base:
        shutil.copyfileobj(base,stream,1<<20)
    stream.write(bytes((-stream.tell())%4))
    layer=gzip.GzipFile(fileobj=stream,mode="wb",filename="",mtime=0,compresslevel=2)
offset=0
def emit(data):
    global offset
    offset+=len(data)
    if layer is None:output.extend(data)
    else:layer.write(data)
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
file("probe",(scratch/"probe" if land_status else probe).read_bytes(),0o100755)
if unit_worker:
    test=re.search(r"Executable .*? \((.+?)\)",Path(unit_worker).read_text())
    assert test is not None
    file("units-source-tests",Path(test.group(1)).read_bytes(),0o100755)
if len(sys.argv)>1:file("repo",Path(sys.argv[1]).read_bytes(),0o100755)
if len(sys.argv)>2:file("native-tests",Path(sys.argv[2]).read_bytes(),0o100755)
if len(sys.argv)>3:file("cli-tests",Path(sys.argv[3]).read_bytes(),0o100755)
if len(sys.argv)>4:file("workspace-tests",Path(sys.argv[4]).read_bytes(),0o100755)
repo_root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
if os.environ.get("SEMIO_GUEST_RELEASE_CHECKOUT")=="1":
    import hashlib
    proofs=ticket/"🗑️generated/routes"
    linux=json.loads(Path(os.environ["SEMIO_GUEST_RELEASE_SUBJECT"]).read_bytes())
    repo_root=Path(linux["root"])
    assert json.loads((repo_root/".snapshot.json").read_bytes())["digest"]==linux["cut"]
    assert hashlib.sha256(Path(sys.argv[1]).read_bytes()).hexdigest()==linux["sha256"]

fixture=repo_root/"🧰️framework/🔨️modules/📁️filesystem/🛡️durability/🔀️rename/🧪️tests/cases.json"
file("rename-cases.json",fixture.read_bytes(),0o100644)
directories=set()
def entry(name,data,mode=0o100644,modified=0):
    for parent in reversed(Path(name).parents):
        word=str(parent)
        if word!="." and word not in directories:
            file(word,b"",0o40755);directories.add(word)
    file(name,data,mode,modified)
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
    from zipfile import ZipFile
    dash=repo_root/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
    journeys=dash/"🧪️tests/🧭️journeys/📦️packages/🦀️rust"
    def dashboard_asset(source):
        entry("proof/"+str(source.relative_to(repo_root)),source.read_bytes())
    for relative in ("package.json","📋️project.json"):
        dashboard_asset(repo_root/relative)
    tui_fixtures="🧰️framework/🔨️modules/🖱️ui/⌨️tui/🧪️tests/🧫️fixtures/"
    for relative in ("⌨️input-decoding/🔣️.json","📏️text-width/🪟️console/🔣️.json"):
        dashboard_asset(repo_root/(tui_fixtures+relative))
    entry("dashboard-journeys-root",str(Path("/proof")/journeys.relative_to(repo_root)).encode())
    dashboard_asset(journeys/"Cargo.toml")
    fixture=dash/"🧪️tests/🧫️fixtures/🧭️journeys"
    bundle=os.environ.get("SEMIO_GUEST_DASHBOARD_FIXTURE_BUNDLE")
    runtime_fixture=fixture/"🏗️workspace/📜️script.ts"
    for source in fixture.rglob("*"):
        if source==runtime_fixture and bundle:
            compiled=Path(bundle).resolve(strict=True)
            assert compiled.is_relative_to(ticket/"🗑️generated") and compiled.is_file(), "caller-owned fixture bundle required"
            entry("proof/"+str(source.relative_to(repo_root)),compiled.read_bytes())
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
    file("dash-journeys",driver_bytes,0o100755)
    if load_report:=os.environ.get("SEMIO_GUEST_DASHBOARD_LOAD_LOG"):
        load=re.search(r"Executable .*? \((.+?)\)",Path(load_report).read_text())
        assert load is not None
        file("dash-load",Path(load.group(1)).read_bytes(),0o100755)
    binary=Path(os.environ.get("SEMIO_GUEST_DASHBOARD_BINARY",store/"build/aarch64-unknown-linux-musl/debug/semio"))
    executable_bytes=binary.read_bytes()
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
        suite_schema=repo_root/"🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🧬️schema/🔣️.json"
        for law in [registry,repo_root/json.loads(registry.read_bytes())["language"]["protocol"],suite_schema,
                    *(policy/name for name in ("🔣️.json","🧬️schema/🔣️.json","📖️texts/🔣️.json")),
                    *(repo_root/row["table"] for row in json.loads((policy/"🔣️.json").read_bytes())["tables"])]:
            dashboard_asset(law)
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
        for component in ("✅️verification/🟨️.mjs","🧬️schema/🧬️generation.json","🧬️schema/🔣️.json"):
            entry("oci-root/workspaces/semio/"+str(folder/component),(repo_root/folder/component).read_bytes())
    entry("runc",(ticket/"🗑️generated/devcontainer-base/runc").read_bytes(),0o100755)
file("TRAILER!!!",b"",0)
if layer is not None:
    layer.close()
    stream.close()
else:
    extra=gzip.compress(bytes(output),compresslevel=2,mtime=0)
    base=(store/"initramfs").read_bytes()
    with initrd_path.open("wb") as stream:
        stream.write(base+bytes((-len(base))%4)+extra)
        if os.environ.get("SEMIO_GUEST_OCI")=="1":
            stream.write(bytes((-stream.tell())%4))
            with (ticket/"🗑️generated/devcontainer-base/rootfs.cpio.gz").open("rb") as root_layer:shutil.copyfileobj(root_layer,stream)
    del extra,base
del output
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
