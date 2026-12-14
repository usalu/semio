import json
import posixpath
import sqlite3
from pathlib import Path


fixture = json.loads(Path(__file__).with_name("snapshot-missing-import-hints.json").read_text())
root = "checkout"
directory = root + "/framework/modules/process/build"
connection = sqlite3.connect(":memory:")
connection.execute("create table resolution (target text, live boolean)")
connection.executemany(
    "insert into resolution values (?, ?)",
    [(posixpath.normpath(posixpath.join(directory, row["specifier"])), row["live"]) for row in fixture["imports"]],
)
actual = [
    suffix
    for (suffix,) in connection.execute(
        "select distinct substr(target, ?) from resolution where live and target like ? order by 1",
        (len(directory) + 2, directory + "/%"),
    )
]
inside_checkout = connection.execute(
    "select count(distinct target) from resolution where live and target like ?",
    (root + "/%",),
).fetchone()[0]
assert inside_checkout == len(actual)
assert actual == fixture["expectedSuffixes"], actual
print(f"SQLite oracle matched {len(fixture['imports'])} cases and {len(actual)} canonical target")
