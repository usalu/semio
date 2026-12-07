"""🟢 Qualify native Node with the marked public version fixture."""
from pathlib import Path
import runpy,sys
ticket=Path(__file__).resolve().parent
actor=ticket/"🗑️generated/micromamba-verify/repo"
initializer=ticket/"🗑️generated/capacity-lock-actor"
sys.argv=[str(ticket/"verify-native-runtime-versions.py"),str(actor),str(actor),str(initializer)]
proof=runpy.run_path(sys.argv[0],run_name="qualified_fixture")
proof["installed"](True,False,("node",))
