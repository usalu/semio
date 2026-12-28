from random import Random

CHUNK = 65536
FANOUT = 2048

def check(size, start, end):
    level = 0
    span = CHUNK
    while span < size:
        span *= FANOUT
        level += 1
    leaves = 0 if start == end else (end - 1) // CHUNK - start // CHUNK + 1
    frontier_limit = min(leaves, 1 + level * (FANOUT - 1))
    scratch_limit = 0 if not leaves or not level else min((size + CHUNK - 1) // CHUNK, FANOUT)
    frontier = [(0, size, level)] if leaves else []
    while frontier:
        assert len(frontier) <= frontier_limit
        offset, length, depth = frontier.pop()
        if depth:
            child_span = CHUNK * FANOUT ** (depth - 1)
            count = (length + child_span - 1) // child_span
            assert count <= scratch_limit
            children = [(offset + i * child_span, min(child_span, length - i * child_span), depth - 1) for i in range(count)]
            frontier.extend(reversed([x for x in children if x[0] < end and x[0] + x[1] > start]))

rng = Random(23)
for size in [1, CHUNK, CHUNK + 1, CHUNK * FANOUT, CHUNK * FANOUT + 1, 1 << 30]:
    samples = [(0, 0), (0, 1), (0, size), (size - 1, size)]
    for _ in range(10):
        a, b = sorted((rng.randrange(size + 1), rng.randrange(size + 1)))
        samples.append((a, b))
    for start, end in samples:
        check(size, start, end)
print("range bounds: 84 deterministic cases passed")
