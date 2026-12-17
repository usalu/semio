import sqlite3


def compare(a, b, counters):
    counters[0] += 1
    for x, y in zip(a, b):
        counters[1] += 1
        if x != y:
            return -1 if x < y else 1
    return (len(a) > len(b)) - (len(a) < len(b))


def index(keys):
    counters = [0, 0]
    src = list(range(len(keys)))
    width = 1
    while width < len(src):
        dst = []
        for start in range(0, len(src), 2 * width):
            left, right, end = start, min(start + width, len(src)), min(start + 2 * width, len(src))
            mid = right
            while left < mid and right < end:
                if compare(keys[src[left]], keys[src[right]], counters) <= 0:
                    dst.append(src[left]); left += 1
                else:
                    dst.append(src[right]); right += 1
            dst.extend(src[left:mid]); dst.extend(src[right:end])
        src = dst
        width *= 2
    duplicate = any(compare(keys[src[i - 1]], keys[src[i]], counters) == 0 for i in range(1, len(src)))
    return src, duplicate, counters


def lookup(keys, order, key, counters):
    lo, hi = 0, len(order)
    while lo < hi:
        mid = (lo + hi) // 2
        relation = compare(keys[order[mid]], key, counters)
        if relation < 0: lo = mid + 1
        else: hi = mid
    return order[lo] if lo < len(order) and compare(keys[order[lo]], key, counters) == 0 else None


def run(n):
    keys = [(b"x" * 128) + f"{i:08d}".encode() for i in reversed(range(n))]
    order, duplicate, counts = index(keys)
    db = sqlite3.connect(":memory:")
    db.execute("create table item (position integer, key blob)")
    db.executemany("insert into item values (?, ?)", enumerate(keys))
    expected = [r[0] for r in db.execute("select position from item order by key, position")]
    assert order == expected and not duplicate
    for key in (keys[0], keys[n // 2], keys[-1], b"missing"):
        found = lookup(keys, order, key, counts)
        row = db.execute("select position from item where key = ?", (key,)).fetchone()
        assert found == (row[0] if row else None)
    _, duplicate, _ = index(keys + [keys[0]])
    assert duplicate == bool(db.execute("select exists(select key from (select key from item union all select ?) group by key having count(*) > 1)", (keys[0],)).fetchone()[0])
    print(f"nodes={n} comparisons={counts[0]} byte_comparisons={counts[1]} original_duplicate_comparisons={n * (n - 1) // 2}")


for n in (128, 256, 512, 1024): run(n)
