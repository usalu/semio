"""🧩️ Oracle of shard 10 of the three-views sweep: the oracles of the case `three-views`, which read the raw rows of the subject run.

@see ../🧊️three-views/🐍️.py
"""
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path

from semio_repo_test import Adapter

spec = spec_from_file_location("three_views", Path(__file__).resolve().parent.parent / "🧊️three-views" / "🐍️.py")
three_views = module_from_spec(spec)
spec.loader.exec_module(three_views)


def adapter() -> Adapter:
    return Adapter("python").oracle("every-instant", three_views.every_instant).oracle("default-pose-one-object", three_views.default_pose_one_object)
