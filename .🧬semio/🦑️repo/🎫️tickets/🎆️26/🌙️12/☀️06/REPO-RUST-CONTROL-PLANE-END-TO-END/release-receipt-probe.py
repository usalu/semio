"""🔏 Run one public check only after its private producer has published a verified receipt."""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
import runpy
import sys

ticket = Path(__file__).parent
checks = {
    "warm-go": ("native-warm-go-tool-setup-public.py", ()),
    "scheduler": ("scheduler-query-public.py", ("--scheduler",)),
}
log, check = sys.argv[1:]
script, flags = checks[check]
sys.dont_write_bytecode = True
loader = spec_from_file_location("public_receipt", ticket / "held-public-qualification.py")
module = module_from_spec(loader)
loader.loader.exec_module(module)
log = Path(log)
module.wait_for_run(log)
binary, digest = module.qualification(log, frozen=True)
path = ticket / script
sys.argv = [str(path), str(binary), digest, *flags]
runpy.run_path(str(path), run_name="__main__")
