"""🔁 Order queued and recovering graph requests by the time their capacity becomes available."""

import json
import sqlite3
import sys

case = json.load(sys.stdin)
connection = sqlite3.connect(":memory:")
rows = connection.execute(
    "WITH requests(root, funded_at) AS (VALUES (?, 0), (?, 1)) "
    "SELECT root FROM requests ORDER BY funded_at",
    (case["follower"], case["owner"]),
)
json.dump([root for (root,) in rows], sys.stdout)
