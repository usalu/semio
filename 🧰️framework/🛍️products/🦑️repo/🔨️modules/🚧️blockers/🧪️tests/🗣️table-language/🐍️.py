"""🐍️ Python oracle of the table language case: the independent table model of 🔮️oracles/🐍️.py answers what the subjects are compared with.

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
        .oracle("table-has-one-header-in-one-language", support.tables)
    )
