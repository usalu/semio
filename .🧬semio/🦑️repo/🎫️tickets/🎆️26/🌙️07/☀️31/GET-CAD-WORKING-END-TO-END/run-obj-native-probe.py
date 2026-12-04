from pathlib import Path
import subprocess

p = Path(__file__).parent
b = Path("/Users/ueli/t/cad-test/b/debug/build")
a = ["repo", "capacity", "run", "--memory=2048", "--cpu=1", "--", "repo", "tools", "exec", "rustc", "--", "--edition=2021", str(p / "obj-native-probe.rs"), "-o", str(p / "🗑️generated/obj-native-probe")]
for d in b.glob("*/*/out"):
    a += ["-L", "dependency=" + str(d)]
for n in ["semio_framework_3d_brep_mesh_io", "semio_framework_3d_brep_representation"]:
    f = next(b.glob(n.replace("_", "-") + "/*/out/lib" + n + "-*.rlib"))
    a += ["--extern", n + "=" + str(f), "--extern", n + "=" + str(f.with_suffix(".rmeta"))]
subprocess.run(a, check=True)
