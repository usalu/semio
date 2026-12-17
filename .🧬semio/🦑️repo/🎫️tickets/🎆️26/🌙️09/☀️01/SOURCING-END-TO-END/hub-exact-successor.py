from pathlib import Path
import os, runpy, sys
here = Path(__file__).resolve().parent
os.environ["S_HUB_EXACT_SOURCE_CUT"] = "92341095ddbde768f59d060a30a98831006a0c18a248a216248bc8ec1d9a6ebb"
sys.argv = [str(here / "hub-user-route-supervisor.py"), "hub-exact-serial-dec16"]
runpy.run_path(sys.argv[0], run_name="__main__")
