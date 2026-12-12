"""🔮 Recompute reservations with SQLite's window and JSON functions."""
import json
import sqlite3
import sys

data = json.load(sys.stdin)
policy = data["policy"]
with sqlite3.connect(":memory:") as connection:
    results = connection.execute(
        """
        WITH samples AS (
            SELECT case_row.key AS case_id, sample.value AS peak,
                   row_number() OVER (PARTITION BY case_row.key ORDER BY sample.key DESC) AS age
            FROM json_each(:cases) AS case_row, json_each(case_row.value, '$.history') AS sample
        ), ranked AS (
            SELECT case_id, peak, row_number() OVER (PARTITION BY case_id ORDER BY peak) AS rank,
                   count(*) OVER (PARTITION BY case_id) AS size
            FROM samples WHERE age <= :keep
        ), quantiles AS (
            SELECT case_id, peak FROM ranked WHERE rank = (size * :percentile + 99) / 100
        )
        SELECT coalesce(peak + max(:minimum, (peak * :margin + 99) / 100),
                        json_extract(case_row.value, '$.fallbackMegabytes'))
        FROM json_each(:cases) AS case_row LEFT JOIN quantiles ON case_id = case_row.key
        ORDER BY case_row.key
        """,
        dict(cases=json.dumps(data["cases"]), keep=policy["historyKeep"],
             percentile=policy["percentile"], minimum=policy["minimumMarginMegabytes"],
             margin=policy["marginPercent"]),
    )
    print(json.dumps([row[0] for row in results]))
