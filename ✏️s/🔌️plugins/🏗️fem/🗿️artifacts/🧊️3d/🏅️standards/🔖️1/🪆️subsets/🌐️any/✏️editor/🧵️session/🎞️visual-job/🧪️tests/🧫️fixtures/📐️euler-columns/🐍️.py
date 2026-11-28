"""Independent (stdlib only) reference for the Euler column buckling vector.

For each column it prints the closed form pi^2 EI / (K L)^2 and the lowest load factor of the
discretised Euler-Bernoulli pencil K phi = lambda (-Kg) phi found by bisection on the LDL^T inertia.
"""
import json, math, sys

def beam(le, ei):
    k = [[12, 6*le, -12, 6*le], [6*le, 4*le*le, -6*le, 2*le*le], [-12, -6*le, 12, -6*le], [6*le, 2*le*le, -6*le, 4*le*le]]
    return [[ei / le**3 * v for v in row] for row in k]

def geo(le, p):
    g = [[36, 3*le, -36, 3*le], [3*le, 4*le*le, -3*le, -le*le], [-36, -3*le, 36, -3*le], [3*le, -le*le, -3*le, 4*le*le]]
    return [[p / (30*le) * v for v in row] for row in g]

def assemble(n, length, ei, load, fixed):
    le = length / n
    size = 2 * (n + 1)
    k = [[0.0]*size for _ in range(size)]
    g = [[0.0]*size for _ in range(size)]
    for e in range(n):
        ke, ge = beam(le, ei), geo(le, load)
        for i in range(4):
            for j in range(4):
                k[2*e+i][2*e+j] += ke[i][j]
                g[2*e+i][2*e+j] += ge[i][j]
    free = [i for i in range(size) if i not in fixed]
    return [[k[i][j] for j in free] for i in free], [[g[i][j] for j in free] for i in free]

def negative_pivots(matrix):
    n = len(matrix)
    a = [row[:] for row in matrix]
    count = 0
    for i in range(n):
        pivot = a[i][i]
        if pivot < 0: count += 1
        if pivot == 0: pivot = 1e-300
        for r in range(i+1, n):
            f = a[r][i] / pivot
            if f:
                for c in range(i, n):
                    a[r][c] -= f * a[i][c]
    return count

def lowest_factor(n, length, ei, fixed):
    k, g = assemble(n, length, ei, 1.0, fixed)
    size = len(k)
    low, high = 0.0, 1.0
    def count(lmb):
        return negative_pivots([[k[i][j] - lmb * g[i][j] for j in range(size)] for i in range(size)])
    while count(high) == 0:
        high *= 2
    for _ in range(200):
        mid = (low + high) / 2
        if count(mid) == 0: low = mid
        else: high = mid
    return (low + high) / 2

if __name__ == "__main__":
    vector = json.load(open(sys.argv[1], encoding="utf-8"))
    for c in vector["columns"]:
        ei = vector["youngsModulus"] * c["inertia"]
        exact = math.pi**2 * ei / (c["effectiveLengthFactor"] * c["length"])**2
        fixed = set(c["fixedBeamDofs"])
        found = lowest_factor(c["elements"], c["length"], ei, fixed)
        print(c["name"], "closed", exact, "discrete", found, "ratio", found / exact)
