#!/usr/bin/env python3
"""🎫️ Returns the cancel token alias the projection law borrowed before its caller retires: store-apply-4.py <root>."""
import sys

path = sys.argv[1] + "🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🔗️remote/🧩️pair/🧪️tests/🔬️unit/🦀️.rs"
text = open(path, encoding="utf-8").read()
old = "        caller.fund_closure(65536, 0); caller.retire(grant);\n    }\n}\n\n#[tokio::test]\nasync fn authenticated_hub"
new = "        caller.return_alias(cancel, grant);\n        caller.fund_closure(65536, 0); caller.retire(grant);\n    }\n}\n\n#[tokio::test]\nasync fn authenticated_hub"
assert text.count(old) == 1
open(path, "w", encoding="utf-8").write(text.replace(old, new))
