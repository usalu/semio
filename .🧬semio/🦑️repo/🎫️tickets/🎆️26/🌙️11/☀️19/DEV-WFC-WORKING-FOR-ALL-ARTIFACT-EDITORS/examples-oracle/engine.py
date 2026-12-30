"""Independent Python replica of the WFC engine's collapse (standard library only): same generator, entropy order, value roulette, arc propagation and backtracking."""

import heapq
import math
import struct

MASK = (1 << 64) - 1


class Rng:
    def __init__(self, seed):
        cursor, state = seed, []
        for _ in range(4):
            cursor = (cursor + 0x9E3779B97F4A7C15) & MASK
            z = cursor
            z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
            z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
            state.append(z ^ (z >> 31))
        self.s = state

    def next_f64(self):
        s = self.s
        x = (s[1] * 5) & MASK
        result = ((((x << 7) | (x >> 57)) & MASK) * 9) & MASK
        t = (s[1] << 17) & MASK
        s[2] ^= s[0]
        s[3] ^= s[1]
        s[1] ^= s[2]
        s[0] ^= s[3]
        s[2] ^= t
        s[3] = ((s[3] << 45) | (s[3] >> 19)) & MASK
        return (result >> 11) * (1.0 / (1 << 53))


def bits(mask):
    while mask:
        low = mask & -mask
        yield low.bit_length() - 1
        mask ^= low


def solve(weights, allowed, arcs, seed, domains=None, fixed=None, limit=20000):
    """allowed[relation][pattern] is a bit mask, arcs[node] a list of (target, relation) in engine order. Returns (assignment or None, backtracks)."""
    n, patterns = len(arcs), len(weights)
    fixed = fixed or {}
    wlnw = [w * math.log(w) for w in weights]
    full = (1 << patterns) - 1
    dom, count, wsum, lsum = [], [], [], []
    queue, queued, head = [], [False] * n, 0
    heap, keys = [], [None] * n
    trail = []

    def key_of(node):
        entropy = math.log(wsum[node]) - lsum[node] / wsum[node] if wsum[node] > 0 else 0.0
        return struct.unpack("<Q", struct.pack("<d", entropy))[0]

    def push_entropy(node):
        if count[node] > 1:
            key = key_of(node)
            if keys[node] != key:
                keys[node] = key
                heapq.heappush(heap, (key, node))
        else:
            keys[node] = None

    def push_queue(node):
        if not queued[node]:
            queued[node] = True
            queue.append(node)

    def remove(node, pattern):
        if not dom[node] >> pattern & 1:
            return
        dom[node] &= ~(1 << pattern)
        count[node] -= 1
        wsum[node] -= weights[pattern]
        lsum[node] -= wlnw[pattern]
        trail.append((node, pattern))

    contradiction = False
    for node in range(n):
        mask = domains[node] if domains else full
        if node in fixed:
            mask &= 1 << fixed[node]
        total = logs = 0.0
        size = 0
        for p in bits(mask):
            size += 1
            total += weights[p]
            logs += wlnw[p]
        dom.append(mask)
        count.append(size)
        wsum.append(total)
        lsum.append(logs)
        if size == 0:
            contradiction = True
        push_queue(node)
        push_entropy(node)

    rng = Rng(seed)
    decisions = []
    backtracks = 0
    support_cache = [{} for _ in allowed]
    while True:
        while not contradiction and head < len(queue):
            source = queue[head]
            head += 1
            queued[source] = False
            for target, relation in arcs[source]:
                cache = support_cache[relation]
                support = cache.get(dom[source])
                if support is None:
                    row, support = allowed[relation], 0
                    for p in bits(dom[source]):
                        support |= row[p]
                    cache[dom[source]] = support
                gone = dom[target] & ~support
                if gone:
                    for p in bits(gone):
                        remove(target, p)
                    if count[target] == 0:
                        contradiction = True
                        break
                    push_queue(target)
                    push_entropy(target)
        if contradiction:
            if not decisions:
                return None, backtracks
            node, candidate, mark = decisions.pop()
            backtracks += 1
            if backtracks > limit:
                return None, backtracks
            while len(trail) > mark:
                changed = trail[-1][0]
                while len(trail) > mark and trail[-1][0] == changed:
                    _, pattern = trail.pop()
                    dom[changed] |= 1 << pattern
                    count[changed] += 1
                    wsum[changed] += weights[pattern]
                    lsum[changed] += wlnw[pattern]
                push_entropy(changed)
            contradiction = False
            queue, head = [], 0
            queued = [False] * n
            remove(node, candidate)
            if count[node] == 0:
                contradiction = True
            else:
                push_queue(node)
                push_entropy(node)
            continue
        queue, head = [], 0
        if all(c == 1 for c in count):
            return [d.bit_length() - 1 for d in dom], backtracks
        node = None
        while heap:
            key, candidate = heapq.heappop(heap)
            if keys[candidate] == key:
                keys[candidate] = None
                if count[candidate] > 1:
                    node = candidate
                    break
        if node is None:
            return None, backtracks
        total = 0.0
        for p in bits(dom[node]):
            total += weights[p]
        target = rng.next_f64() * total
        running, chosen = 0.0, None
        for p in bits(dom[node]):
            chosen = p
            running += weights[p]
            if running >= target:
                break
        decisions.append((node, chosen, len(trail)))
        for p in bits(dom[node]):
            if p != chosen:
                remove(node, p)
        push_entropy(node)
        queued = [False] * n
        queue, head = [], 0
        push_queue(node)
