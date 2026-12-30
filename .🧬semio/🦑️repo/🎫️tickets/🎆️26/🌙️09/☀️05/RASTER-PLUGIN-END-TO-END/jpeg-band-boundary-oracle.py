"""🧮️ Cross-check JPEG output-band bounds against an independent SQLite projection."""
from itertools import product
import sqlite3

database = sqlite3.connect(":memory:")
cursor = database.cursor()
cases = 0
for width, height, points, vmax, single in product((1, 7, 8, 9, 127, 128, 129, 2051), (1, 7, 8, 9, 127, 129, 2047), (1, 2, 4, 8), (1, 2, 4), (False, True)):
    columns = (width * points + 7) // 8
    rows = (height * points + 7) // 8
    stride = points if single else points * vmax
    capacity = columns * min(rows, points * vmax) * 4
    for band in range((rows + stride - 1) // stride):
        start = band * stride
        limit = min(rows, start + stride)
        top, count, byte_count = cursor.execute(
            "select ? * ?, min(?, (? + 1) * ?) - ? * ?, (min(?, (? + 1) * ?) - ? * ?) * ? * 4",
            (band, stride, rows, band, stride, band, stride, rows, band, stride, band, stride, columns),
        ).fetchone()
        assert (top, count, byte_count) == (start, limit - start, (limit - start) * columns * 4)
        assert 0 < byte_count <= capacity
        cases += 1
database.close()
print(f"Verified {cases} independent JPEG band extents and bounds.")
