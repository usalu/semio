from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path

spec = spec_from_file_location("browser_acceptance", Path(__file__).with_name("run-browser-acceptance.py"))
module = module_from_spec(spec)
spec.loader.exec_module(module)
module.CASES = {"network-startup": ("network-startup.ts",)}
raise SystemExit(module.main())
