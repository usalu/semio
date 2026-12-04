"""🧪 Link the prepared Forest probe against one pre-existing native compiler store."""
from pathlib import Path
import subprocess
p = Path(__file__).parent
b = Path("/Users/ueli/t/cad-test-b/debug/build")
a = ["repo", "capacity", "run", "--memory=2048", "--cpu=1", "--", "repo", "tools", "exec", "rustc", "--", "--edition=2021", str(p / "🗑️generated/obj-native-forest/probe.rs"), "-o", str(p / "🗑️generated/obj-native-forest/probe")]
for d in b.glob("*/*/out"):
    a += ["-L", "dependency=" + str(d)]
for n in ["semio_framework_3d_brep_engine", "semio_framework_mesh_engine"]:
    files = list(b.glob(n.replace("_", "-") + "/*/out/lib" + n + "-*.rlib"))
    key = {"semio_framework_3d_brep_engine": "d4979fb560f1b05e", "semio_framework_mesh_engine": "6b81ef3a81cb6715"}[n]
    files = [f for f in files if key in f.name]
    assert len(files) == 1, (n, files)
    a += ["--extern", n + "=" + str(files[0]), "--extern", n + "=" + str(files[0].with_suffix(".rmeta"))]
subprocess.run(a, check=True)
