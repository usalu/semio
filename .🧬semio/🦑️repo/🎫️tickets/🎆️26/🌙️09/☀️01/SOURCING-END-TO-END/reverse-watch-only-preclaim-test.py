from pathlib import Path
import importlib.util
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("watch_preclaim", HERE / "reverse-watch-only.py")
watch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(watch)

class ClaimReached(Exception):
    pass

with patch.object(Path, "mkdir", side_effect=ClaimReached) as mkdir:
    try:
        watch.main()
    except ClaimReached:
        if mkdir.call_args.args or mkdir.call_args.kwargs:
            raise RuntimeError("Unexpected operation before output claim")
        print("Read-only preclaim reached without creating output or starting a process")
    else:
        raise RuntimeError("Preclaim test did not intercept output claim")
