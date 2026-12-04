"""🧪 Link the prepared CAD stdio probe against one matched cached native family."""
from pathlib import Path
import subprocess
p = Path(__file__).parent
b = Path("/Users/ueli/t/cad-test-b/debug/build")
a = ["repo", "capacity", "run", "--memory=3584", "--cpu=1", "--", "repo", "tools", "exec", "rustc", "--", "--edition=2021", str(p / "🗑️generated/obj-native-stdio/probe.rs"), "-o", str(p / "🗑️generated/obj-native-stdio/probe")]
for d in b.glob("*/*/out"):
    a += ["-L", "dependency=" + str(d)]
ids = {"semio_framework_3d_brep_engine": "d4979fb560f1b05e", "semio_s_artifact_stdio_obj": "2d59e64ec1771bf1", "semio_s_artifact_stdio_semio_base": "949de6d463fa89e2", "semio_s_artifact_stdio_semio_mesh": "f3bb001de9d502be", "semio_s_artifact_stdio_semio_mesh_export": "f6565586db6c5e8e", "semio_framework_async": "639081860c1e5bf7", "semio_plugin": "f9ae11a2309cd9e8"}
for name, ident in ids.items():
    path = b / name.replace("_", "-") / ident / "out" / ("lib" + name + "-" + ident + ".rlib")
    assert path.is_file() and path.with_suffix(".rmeta").is_file(), path
    a += ["--extern", name + "=" + str(path), "--extern", name + "=" + str(path.with_suffix(".rmeta"))]
subprocess.run(a, check=True)
