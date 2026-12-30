"""📂 Resolve the published model oracle sources from the held acceptance checkout."""

import os
from pathlib import Path


def bim_model_oracle_root():
    """🧭 Return the authored model fixture root from the selected checkout."""
    source = os.environ.get("BIM_SOURCE_ROOT")
    checkout = Path(source) if source is not None else Path.cwd()
    if not checkout.is_absolute():
        raise ValueError("BIM_SOURCE_ROOT must identify an absolute checkout")
    return checkout / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
