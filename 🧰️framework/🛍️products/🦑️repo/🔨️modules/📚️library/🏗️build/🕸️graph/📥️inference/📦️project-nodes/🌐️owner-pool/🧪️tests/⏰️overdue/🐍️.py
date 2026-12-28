"""⏰️ Independent reading: stdin is {"lifetime", "overdue", "cases"}, stdout one boolean per case."""
import json
import sys

given = json.load(sys.stdin)
json.dump([row["ageMilliseconds"] - given["lifetime"] > given["overdue"] for row in given["cases"]], sys.stdout)
