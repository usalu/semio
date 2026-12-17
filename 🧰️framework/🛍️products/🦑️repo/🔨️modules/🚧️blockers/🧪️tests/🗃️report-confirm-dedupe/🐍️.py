"""🐍️ Python oracle of the dedupe case: `jsonschema` and the independent model of 🔮️oracles/🐍️.py answer what the subjects are compared with.

@see ./🥒️.feature
"""

import importlib.util
from pathlib import Path

from semio_repo_test import Adapter

spec = importlib.util.spec_from_file_location("semio_repo_blockers_support", Path(__file__).resolve().parents[1] / "🧰️support" / "🔮️oracle" / "🐍️.py")
support = importlib.util.module_from_spec(spec)
spec.loader.exec_module(support)


def adapter():
    """🔮️ Oracle role only: the Rust and TypeScript subjects are judged against it."""
    return (
        Adapter("python")
        .oracle("fingerprints-are-normalized-sha256", support.fingerprints)
        .oracle("report-confirms-or-creates", support.dedupe)
    )
