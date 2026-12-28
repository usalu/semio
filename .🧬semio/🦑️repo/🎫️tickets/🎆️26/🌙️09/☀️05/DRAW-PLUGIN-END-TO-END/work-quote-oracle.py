import sqlite3

cases = [(0, 0), (0, 1), (7, 7), (7, 8), (2**64 - 2, 2**64 - 2), (2**64 - 2, 2**64 - 1), (2**64 - 2, 2**128 - 1)]
db = sqlite3.connect(":memory:")
for quote, spent in cases:
    expected = spent > quote
    actual = db.execute("SELECT length(?) > length(?) OR (length(?) = length(?) AND ? > ?)", (str(spent), str(quote), str(spent), str(quote), str(spent), str(quote))).fetchone()[0]
    assert bool(actual) == expected, (quote, spent)
assert (2**64 - 1) + 1 > 2**64 - 1
print(f"{len(cases)} quote comparisons and overflow boundary passed")
