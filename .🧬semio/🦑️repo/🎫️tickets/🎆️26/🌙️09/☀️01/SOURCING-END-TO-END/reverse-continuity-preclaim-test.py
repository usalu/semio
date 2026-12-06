from pathlib import Path
import importlib.util
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("continuity_preclaim", HERE / "reverse-continuity.py")
continuity = importlib.util.module_from_spec(spec)
spec.loader.exec_module(continuity)


class ClaimReached(Exception):
    pass


with patch.object(Path, "mkdir", side_effect=ClaimReached) as mkdir:
    try:
        continuity.main()
    except ClaimReached:
        if mkdir.call_args.args != () or mkdir.call_args.kwargs != {}:
            raise RuntimeError("Unexpected operation before custody claim")
        print("Read-only preclaim reached; no output claimed or renewal started")
    else:
        raise RuntimeError("Preclaim test did not intercept the custody claim")
