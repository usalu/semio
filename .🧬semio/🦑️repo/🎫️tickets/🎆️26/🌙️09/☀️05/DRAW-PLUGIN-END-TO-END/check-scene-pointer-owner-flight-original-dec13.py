"""🧪 Run the exact pointer owner cursor against the real original Job Source."""
from pathlib import Path
import sys
p=Path(__file__).parent.resolve(); runner=p/"check-canvas-job-receipt-crates-dec13.py"; text=runner.read_text()
old='test=(ticket/"check-canvas-job-receipt-original-caller-dec13.rs").read_text()'
new=r"""test=(ticket/"scene-pointer-owner-flight-original-test-dec13.rs").read_text().replace("CURSOR_PATH",(ticket/"scene-pointer-owner-retirement-dec13.rs").as_posix()).replace("FLIGHT_PATH",(ticket/"scene-pointer-owner-flight-dec13.rs").as_posix())
        with rsp.open("a") as f:
            for pkg in ("semio-framework-value", "semio-framework-value-testing-allocator"):
                crate=pkg.replace("-","_"); digest=known[crate]
                old=cache/pkg/digest/"out"/("lib"+crate+"-"+digest)
                for ext in (".rmeta",".rlib"):
                    f.write("--extern\n"+crate+"="+str(old.with_suffix(ext))+"\n")"""
assert text.count(old)==1
text=text.replace(old,new)
sys.argv=[str(runner),"wgpu-canvas-job-receipt-dec13r3","--link-caller"]
exec(compile(text,str(runner),"exec"),{"__file__":str(runner),"__name__":"__main__"})
