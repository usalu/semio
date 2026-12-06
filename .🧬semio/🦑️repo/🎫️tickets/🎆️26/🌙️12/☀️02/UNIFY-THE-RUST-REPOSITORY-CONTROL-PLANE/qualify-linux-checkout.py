"""🐧️ Build the full Linux ARM64 release from the same immutable checkout as the macOS qualification."""
from pathlib import Path
import hashlib,json,os,re,shutil,subprocess,sys,tempfile
sys.dont_write_bytecode = True
ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
if len(sys.argv)!=3 and not (len(sys.argv)==6 and sys.argv[3]=="--retire-qualified"):
    raise SystemExit("Pass the sealed checkout and its verified materials receipt, optionally --retire-qualified <prior cut> <admission log>")
cut=Path(sys.argv[1]).resolve(strict=True)
from verify_platform_source import verify_platform_source
from release_subject import identify
from cross_target_cache import prepare_cross_target
from guest_capsule_archive import capsule_file
seal=Path(sys.argv[2]).resolve(strict=True)
subject=verify_platform_source(cut,seal)
receipt=json.loads((cut/".snapshot.json").read_bytes())
with (cut/".snapshot.rows").open("rb") as rows:
    assert receipt["digest"]==subject["sourceDigest"]==hashlib.file_digest(rows,"sha256").hexdigest()
q=Path(receipt["origin"])
assert cut.parent==q/".cache/s" and cut.name==receipt["digest"][:12]
work=generated/"linux-release"/cut.name
work.mkdir(parents=True,exist_ok=True)
target="aarch64-unknown-linux-musl"
cache=work.parent/"verified-cargo"
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
cargo=toolchain/"bin/cargo"
linker=generated/"linux-lease-cc"
manifest=next(cut.glob("🧰*/🛍*/🦑*/🔨*/⌨️cli/📦*/🦀*rust/Cargo.toml"))
bun=Path(os.environ["SEMIO_TOOL_BUN"]) if os.environ.get("SEMIO_TOOL_BUN") else next((Path.home()/"Library/Caches/semio/runtimes/bun").glob("*/bun"))
env=dict(os.environ,CARGO_HOME=str(generated/"cargo-home"),RUSTC=str(toolchain/"bin/rustc"),
    RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="",
    SEMIO_BUILD_MODE="release",SEMIO_WORKSPACE_ROOT=str(cut),SEMIO_TOOL_BUN=str(bun),
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(linker),CC_aarch64_unknown_linux_musl=str(linker),
    AR_aarch64_unknown_linux_musl=str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/llvm-ar"),
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS="-Clink-arg=-fuse-ld="+str(toolchain/"lib/rustlib/aarch64-apple-darwin/bin/gcc-ld/ld.lld"))
env.pop("CARGO_ENCODED_RUSTFLAGS",None)
env.pop("RUSTFLAGS",None)
attempt=os.environ.get("SEMIO_QUALIFICATION_LINUX_ATTEMPT", "")
if attempt and not re.fullmatch(r"[a-z][a-z0-9-]{0,30}", attempt):
    raise ValueError("Invalid Linux qualification attempt name")
log_name=cut.name+"-linux-build"+("-"+attempt if attempt else "")+".log"
native_materials=(generated/"linux-lease-sysroot",Path("/usr/bin/clang"))
if len(sys.argv)==6:
    prior=sys.argv[4]
    if not re.fullmatch(r"[a-f0-9]{12}",prior):
        raise ValueError("A prior qualified checkout ID is required")
    routes=generated/"routes"
    previous=json.loads((routes/(prior+"-linux-subject.json")).read_bytes())
    compiled=json.loads((routes/(prior+"-linux-build-verified.json")).read_bytes())
    guest=json.loads((routes/(prior+"-linux-capsule-verified.json")).read_bytes())
    frozen=Path(previous["binary"])
    prior_source=previous["cut"]
    if (prior_source[:12]!=prior or previous["target"]!=target
            or compiled["source"]!=prior_source or guest["source"]!=prior_source
            or compiled["binary"]!=previous["sha256"] or guest["binary"]!=previous["sha256"]
            or guest["exit"]!=0 or guest["virtualizerExit"]!=0 or guest["failures"]
            or not frozen.resolve(strict=True).is_relative_to(work.parent/prior)
            or frozen.stat().st_nlink!=1 or frozen.stat().st_size!=previous["bytes"]
            or identify(frozen)["binaryDigest"]!=previous["sha256"]):
        raise ValueError("The previous Linux release has no independent frozen binary and guest witness")
    boot=Path(guest["serial"]).with_name("probe-initrd")
    with capsule_file(boot) as resolved, resolved.open("rb") as stream:
        if hashlib.file_digest(stream,"sha256").hexdigest()!=guest["capsuleSha256"]:
            raise ValueError("The verified guest boot media changed")
    observation=Path(sys.argv[5]).resolve(strict=True)
    if not observation.is_relative_to(routes):
        raise ValueError("A ticket admission log is required")
    rows=[json.loads(line) for line in observation.read_text().splitlines() if line.startswith('{"cache":')]
    admission,=rows
    namespace,=Path(admission["cache"]).resolve(strict=True).relative_to(cache).parts
    if admission["source"]!=prior_source:
        raise ValueError("The cache observation does not identify the prior Source")
    graph=json.loads((routes/(prior+"-linux-unit-graph.json")).read_bytes())
    packages={unit["pkg_id"] for unit in graph["units"] if unit["pkg_id"].startswith("path+file:")}
    if len(packages)!=compiled["firstPartyPackageDirectories"]:
        raise ValueError("The previous compiler unit graph differs from its independent package roster")
    env.pop("SEMIO_QUALIFICATION_MIN_FREE_MIB",None)
    before=shutil.disk_usage(work.parent).free
    with prepare_cross_target(cargo,manifest,cut,receipt["digest"],target,cache,env,q.parent,
                              native_materials=native_materials,retire=(namespace,prior_source,packages)):
        after=shutil.disk_usage(work.parent).free
        print(json.dumps({"retired":prior_source,"source":receipt["digest"],"preservedSha256":previous["sha256"],
                          "preservedCapsuleSha256":guest["capsuleSha256"],"cacheNamespace":namespace,
                          "freeBytesBefore":before,"freeBytesAfter":after,"recoveredBytes":after-before}),flush=True)
    raise SystemExit(0)
with prepare_cross_target(cargo,manifest,cut,receipt["digest"],target,cache,env,q.parent,native_materials=native_materials) as build_env, \
     tempfile.TemporaryDirectory(prefix="export-",dir=work) as directory:
    outputs=Path(directory)
    with (generated/"routes"/log_name).open("wb") as out:
        result=subprocess.run([cargo,"-Z","unstable-options","build","--manifest-path",manifest,
            "--bin","repo","--target",target,"--jobs",os.environ.get("SEMIO_QUALIFICATION_LINUX_JOBS","4"),
            "--release","--frozen","--artifact-dir",outputs],cwd=q.parent,env=build_env,stdout=out,stderr=subprocess.STDOUT)
    if result.returncode:sys.exit(result.returncode)
    exported=outputs/"repo"
    if exported.is_symlink() or not exported.is_file():
        raise ValueError("Cargo did not export a physical ARM64 artifact")
    temporary=outputs/"copy"
    digest=hashlib.sha256()
    bytes_written=0
    with exported.open("rb") as artifact,temporary.open("xb") as frozen:
        for block in iter(lambda:artifact.read(1024*1024),b""):
            digest.update(block)
            frozen.write(block)
            bytes_written+=len(block)
    sha=digest.hexdigest()
    if verify_platform_source(cut,seal) != subject:
        raise ValueError("Held release source changed during compilation")
    binary=work/sha[:16]/"repo"
    binary.parent.mkdir(exist_ok=True)
    temporary.chmod(0o555)
    try:
        os.link(temporary,binary)
    except FileExistsError:
        if identify(binary)["binaryDigest"]!=sha:
            raise ValueError("Existing frozen Linux artifact does not match Cargo export")
    record=dict(root=str(cut),cut=receipt["digest"],target=target,binary=str(binary),bytes=bytes_written,sha256=sha,source=subject)
    published=generated/"routes"/(cut.name+"-linux-subject.json")
    pending=outputs/"subject.json"
    pending.write_text(json.dumps(record))
    os.replace(pending,published)
print(json.dumps(record))
