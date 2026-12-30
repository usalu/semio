from bisect import bisect_right

quantity = 100_000
placed = sorted({0, 7, 99_990, 99_990})
expected = [copy for copy in range(quantity) if copy not in set(placed)]
for index in list(range(64)) + list(range(len(expected) - 100, len(expected))):
    low, high = 0, quantity
    while low < high:
        mid = (low + high) // 2
        if mid + 1 - bisect_right(placed, mid) > index:
            high = mid
        else:
            low = mid + 1
    assert low == expected[index], (index, low, expected[index])
print(f"verified {len(expected)} copies, first and last pages")
