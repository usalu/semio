"""🍎 Build and verify a historical macOS binary under ordinary private capacity."""
from hashlib import file_digest
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
from urllib.parse import unquote, urlsplit

sys.dont_write_bytecode=True
from cross_target_cache import prepare_cross_target, persist_receipt
from release_subject import identify
from verify_platform_source import verify_platform_source

assert sys.platform=="darwin" and len(sys.argv) in (3,4)
plan_only=sys.argv[3:]==["--plan"]
retire_only=sys.argv[3:]==["--retire"]
assert len(sys.argv)==3 or plan_only or retire_only
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
cut,seal=(Path(value).resolve(strict=True) for value in sys.argv[1:3])
materials=verify_platform_source(cut,seal)
digest=materials["sourceDigest"]
target="aarch64-apple-darwin"
if not plan_only and not retire_only:
    profile=json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
    assert profile["id"]==os.environ["SEMIO_HOST_CAPACITY_GRANT"] and profile["memoryMegabytes"]>=3584
    minimum=int(os.environ["SEMIO_QUALIFICATION_MIN_FREE_MIB"])
    assert minimum>=4096
archive=generated/"d"
work=archive/cut.name
if not plan_only and not retire_only:
    work.mkdir(parents=True,exist_ok=True)
routes=generated/"routes"
manifest,=cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml")
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
cargo=toolchain/"bin/cargo"
origin=Path(json.loads((cut/".snapshot.json").read_bytes())["origin"])
bun=Path.home()/"Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
assert bun.is_file()


def xcrun(*args):
    return Path(subprocess.check_output(["/usr/bin/xcrun",*args],text=True,timeout=15).strip()).resolve(strict=True)


clang,linker,sdk=xcrun("--find","clang"),xcrun("--find","ld"),xcrun("--show-sdk-path")
env={**os.environ,"CARGO_HOME":str(generated/"cargo-home"),"RUSTC":str(toolchain/"bin/rustc"),
     "RUSTC_WRAPPER":"","RUSTC_WORKSPACE_WRAPPER":"","SEMIO_BUILD_MODE":"release",
     "SEMIO_WORKSPACE_ROOT":str(cut),"SEMIO_TOOL_BUN":str(bun),"SDKROOT":str(sdk),
     "CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER":str(clang),"CC_aarch64_apple_darwin":str(clang)}
env.pop("RUSTFLAGS",None)
env.pop("CARGO_ENCODED_RUSTFLAGS",None)
env.pop("CARGO_BUILD_TARGET",None)
compiler=subprocess.check_output([env["RUSTC"],"-vV"],cwd=origin.parent,env=env,text=True,timeout=15)
assert "host: "+target in compiler.splitlines()
plan_args=["-Z","unstable-options","build","--manifest-path",str(manifest),"--bin","repo","--release","--frozen"]
graph=subprocess.check_output([cargo,*plan_args,"--unit-graph"],env=env,cwd=origin.parent,timeout=180)
graph_file=routes/(cut.name+"-macos-private-unit-graph.json")
if not retire_only:
    graph_file.write_bytes(graph)
units=json.loads(graph)["units"]
checkout=set()
for unit in units:
    origin_spec,_,_=unit["pkg_id"].rpartition("#")
    if origin_spec.startswith("path+file:"):
        package=Path(unquote(urlsplit(origin_spec.removeprefix("path+")).path)).resolve(strict=True)
        assert package.is_relative_to(cut)
        checkout.add(package)
settings=sdk/"SDKSettings.json"
if not settings.is_file():
    settings=sdk/"SDKSettings.plist"
system=sdk/"usr/lib/libSystem.tbd"
assert settings.is_file() and system.is_file()
if plan_only:
    print(json.dumps({"purpose":"private-historical-platform-plan","source":materials,"target":target,
                      "units":len(units),"firstPartyPackageDirectories":len(checkout),"registeredPublication":False}))
    raise SystemExit(0)
native_materials=(clang,linker,settings,system,bun)
if retire_only:
    subject=json.loads((routes/(cut.name+"-macos-private-subject.json")).read_bytes())
    checks=json.loads((routes/(cut.name+"-macos-private-mcp-init.json")).read_bytes())
    frozen=Path(subject["binary"])
    assert subject["source"]==materials and checks["binary"]==subject["sha256"]
    assert frozen.resolve(strict=True)==frozen and frozen.parent.parent==work
    assert identify(frozen)["binaryDigest"]==subject["sha256"]
    with (routes/(cut.name+"-macos-private-admission.log")).open() as receipts:
        admission=next(json.loads(row) for row in receipts if row.startswith('{"cache": '))
    namespace=Path(admission["cache"])
    assert namespace.parent==archive/"c" and admission["source"]==digest
    packages={unit["pkg_id"] for unit in units if unit["pkg_id"].startswith("path+file:")}
    assert len(packages)==subject["firstPartyPackageDirectories"]
    env.pop("SEMIO_QUALIFICATION_MIN_FREE_MIB",None)
    before=shutil.disk_usage(archive).free
    with prepare_cross_target(cargo,manifest,cut,digest,target,archive/"c",env,origin.parent,
                              native_materials=native_materials,retire=(namespace.name,digest,packages)):
        assert identify(frozen)["binaryDigest"]==subject["sha256"]
        after=shutil.disk_usage(archive).free
        print(json.dumps({"retired":digest,"preservedSha256":subject["sha256"],"cacheNamespace":namespace.name,
                          "freeBytesBefore":before,"freeBytesAfter":after,"recoveredBytes":after-before}))
    raise SystemExit(0)
with prepare_cross_target(cargo,manifest,cut,digest,target,archive/"c",env,origin.parent,
                              native_materials=native_materials) as compile_env, \
     TemporaryDirectory(prefix="export-",dir=work) as temporary:
    output=Path(temporary)
    events=routes/(cut.name+"-macos-private-build.jsonl")
    with events.open("wb") as stream:
        result=subprocess.run([cargo,*plan_args,"--jobs","1","--message-format","json-render-diagnostics","--artifact-dir",output],
                              cwd=origin.parent,env=compile_env,stdout=stream,stderr=subprocess.STDOUT)
    if result.returncode:
        raise SystemExit(result.returncode)
    compiled=set()
    with events.open() as stream:
        for line in stream:
            if not line.startswith("{"):
                continue
            row=json.loads(line)
            if row.get("reason")=="compiler-artifact" and row["package_id"].startswith("path+file:"):
                compiled.add(Path(row["manifest_path"]).resolve(strict=True).parent)
    assert compiled==checkout,(sorted(checkout-compiled),sorted(compiled-checkout))
    assert verify_platform_source(cut,seal)==materials
    exported=output/"repo"
    assert exported.is_file() and not exported.is_symlink()
    with exported.open("rb") as stream:
        header=stream.read(32)
        magic,machine,_,kind,commands,command_bytes,_,_=struct.unpack("<8I",header)
        assert (magic,machine,kind)==(0xFEEDFACF,0x0100000C,2)
        assert 1<=commands<=128 and 8*commands<=command_bytes<=exported.stat().st_size-32
    subject=identify(exported)
    assert subject["receiptDigest"] is None
    with exported.open("rb") as stream:
        assert file_digest(stream,"sha256").hexdigest()==subject["binaryDigest"]
    frozen=work/subject["binaryDigest"][:16]/"repo"
    frozen.parent.mkdir(exist_ok=True)
    if frozen.exists():
        assert identify(frozen)==subject
    else:
        copy=output/"frozen"
        shutil.copyfile(exported,copy)
        copy.chmod(0o555)
        assert identify(copy)==subject
        os.link(copy,frozen)
    subprocess.run(["/usr/bin/codesign","--verify",str(frozen)],check=True,timeout=15)
    for arguments in (("--lang=en","--version"),("--lang=en","--help"),("--lang=de","--help")):
        result=subprocess.run([frozen,*arguments],cwd=origin,capture_output=True,timeout=20)
        assert result.returncode==0 and result.stdout
        (routes/(cut.name+"-macos-private-"+"-".join(a.removeprefix("--").replace("=","-") for a in arguments)+".out")).write_bytes(result.stdout)
    record={"purpose":"private-historical-platform-qualification","source":materials,"cut":digest,"root":str(cut),
            "target":target,"binary":str(frozen),"sha256":subject["binaryDigest"],"bytes":frozen.stat().st_size,
            "firstPartyPackageDirectories":len(compiled),"capacityGrant":profile["id"],"publicSmokeChecks":3}
    persist_receipt(routes/(cut.name+"-macos-private-subject.json"),record)
print(json.dumps(record))
