"""Independently check the renderer's table reveal windows with SQLite."""
from json import loads
from pathlib import Path
import sqlite3
from sys import argv

fixture = loads(Path(argv[1]).read_text(encoding="utf-8"))
oracle = sqlite3.connect(":memory:")
columns = """
WITH bounds AS (
  SELECT min(:length, :total) AS length
), fits AS (
  SELECT min(:offset, :total - length) AS current, length
    FROM bounds WHERE length > 0 AND :target < :total
)
SELECT CASE
  WHEN :target BETWEEN current AND current + length - 1 THEN current
  ELSE min(max(:target - length / 2, 0), :total - length)
END, length FROM fits
"""
vertical = """
SELECT max(0, min(:maximum, :offset + CASE
  WHEN :item_top < :top OR :item_bottom - :item_top > :bottom - :top
    THEN :item_top - :top
  WHEN :item_bottom > :bottom THEN :item_bottom - :bottom
  ELSE 0
END))
"""
for case in fixture["columns"]:
    result = oracle.execute(columns, case).fetchone()
    assert (list(result) if result is not None else None) == case["expected"], case
for case in fixture["rows"]:
    top, bottom = case["viewport"]
    item_top, item_bottom = case["item"]
    result = oracle.execute(vertical, {**case, "top": top, "bottom": bottom, "item_top": item_top, "item_bottom": item_bottom}).fetchone()
    assert result == (case["expected"],), case
print(f"SQLite verified {len(fixture['columns'])} column and {len(fixture['rows'])} row reveal cases")
