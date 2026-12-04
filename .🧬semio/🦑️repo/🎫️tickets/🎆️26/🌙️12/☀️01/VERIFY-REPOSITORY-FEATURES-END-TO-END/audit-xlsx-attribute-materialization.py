"""🧪 Run the retained whole-attribute projection and ordered XML oracle.

The indexed committer consumes the exact authored XmlAttr pair from the shared model.
"""
from pathlib import Path
import runpy

runpy.run_path(str(Path(__file__).with_name("audit-xlsx-anchor-attributes.py")))
