"""⌨️ Exercise a frozen public Repo from the standalone human interface in a private workspace."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/"Cargo.toml").is_file())
generated=ticket/"🗑️generated"
routes=generated/"routes"
label,stage,standalone=sys.argv[1:4]
assert label.isalnum()
verified=json.loads((routes/("fleet-release-"+stage+"-macos-qualification.log")).read_text().splitlines()[-1])
subject=verified["subject"]
binary=generated/"accepted"/(subject["binaryDigest"][:16]+"-"+subject["receiptDigest"][:16])/"repo"
assert subject["sourceDigest"].startswith(stage)
assert hashlib.sha256(binary.read_bytes()).hexdigest()==subject["binaryDigest"]
import tempfile
import shutil
import atexit
inputs=[Path(standalone).resolve(strict=True),generated/"dashboard-real-task-qualified-pty"]
frozen=Path(tempfile.mkdtemp(prefix="cq-",dir=generated))
atexit.register(shutil.rmtree,frozen)
for artifact in inputs:
    assert not artifact.is_symlink()
    before=hashlib.sha256(artifact.read_bytes()).digest()
    shutil.copy2(artifact,frozen/artifact.name)
    assert hashlib.sha256((frozen/artifact.name).read_bytes()).digest()==before==hashlib.sha256(artifact.read_bytes()).digest()
dashboard,driver=[frozen/path.name for path in inputs]
fixture=routes/("dashboard-release-"+stage+"-"+label+".test.ts")
fixture.write_text('import "../../verify-dashboard-captured-run.ts";\n')
assert (root/".cache/s"/stage/".snapshot.rows").is_file()
env=dict(os.environ,SEMIO_QUALIFICATION_SOURCE_CUT=str(root/".cache/s"/stage),
         SEMIO_PROOF_WATCH_CHECKOUT=str(root),SEMIO_PROOF_CAPTURED_RUN="1",SEMIO_PROOF_CAPTURED_RUN_REUSE="1",
         SEMIO_PROOF_NATIVE_REPO=str(binary),SEMIO_PROOF_DASHBOARD=str(dashboard),SEMIO_PROOF_DASHBOARD_PTY=str(driver),
         SEMIO_PROOF_PHYSICAL_DEPENDENCIES="/Volumes/semio-input-proof/n/test-deps-e07d4f2d0b/node_modules",
         SEMIO_TEST_ARTIFACT_DIR=str(generated/"art"))
if env.get("SEMIO_PROOF_CURRENT_RECOVERY")=="1":
    roster=json.loads((routes/"disk-recovery-collector-materials.json").read_bytes())
    for name,digest in roster.items():
        assert hashlib.sha256((root/name).read_bytes()).hexdigest()==digest,name
    env["SEMIO_QUALIFICATION_SOURCE_CUT"]=str(root)
    print(json.dumps({"runtimeSource":"current checkout","verifiedRecoveryMaterials":roster},ensure_ascii=False),flush=True)
print(json.dumps(dict(repo=subject["binaryDigest"],dashboard=hashlib.sha256(dashboard.read_bytes()).hexdigest(),
                      driver=hashlib.sha256(driver.read_bytes()).hexdigest())),flush=True)
subprocess.run(["repo","--lang=en","capacity","run","--memory=768","--","repo","--lang=en","tools","exec","--light","bun","--","test","--cwd",str(fixture.parent),"./"+fixture.name],
               cwd=root,env=env,check=True)
