"""WS14 oracle: an independent NumPy plane-stress T6 solve of the two edge-support laws the Rust tests assert.

1. Clamped cantilever (10 x 1, E 1000, nu 0.3, t 0.1) on a structured T6 mesh, edge support = every node with x == 0 (corner and midside) restrained in x and y, tip traction P = 1 -> tip deflection at (10, 0.5) against Timoshenko -40.312 (Rust engine: -40.209, 0.26 %).
2. Plate L x H = 4 x 2 under uniform end traction with a distributed spring k = 50 N/m per m on the left edge (tx), consistent Simpson lumping 1/6, 4/6, 1/6 per quadratic edge -> every left node moves by F / (k H) and the far edge adds sigma L / E.
Run: python ws14-oracle.py
"""
import numpy as np

E, NU, T = 1000.0, 0.3, 0.1
D = E / (1 - NU**2) * np.array([[1, NU, 0], [NU, 1, 0], [0, 0, (1 - NU) / 2]])

def shape6(xi, eta):
    zeta = 1 - xi - eta
    n = np.array([zeta * (2 * zeta - 1), xi * (2 * xi - 1), eta * (2 * eta - 1), 4 * xi * zeta, 4 * xi * eta, 4 * eta * zeta])
    dxi = np.array([-(4 * zeta - 1), 4 * xi - 1, 0, 4 * (zeta - xi), 4 * eta, -4 * eta])
    deta = np.array([-(4 * zeta - 1), 0, 4 * eta - 1, -4 * xi, 4 * xi, 4 * (zeta - eta)])
    return n, dxi, deta

GAUSS = [((1 / 6, 1 / 6), 1 / 6), ((2 / 3, 1 / 6), 1 / 6), ((1 / 6, 2 / 3), 1 / 6)]

def stiffness(xy):
    k = np.zeros((12, 12))
    for (xi, eta), w in GAUSS:
        _, dxi, deta = shape6(xi, eta)
        jac = np.array([[dxi @ xy[:, 0], dxi @ xy[:, 1]], [deta @ xy[:, 0], deta @ xy[:, 1]]])
        grad = np.linalg.solve(jac, np.vstack([dxi, deta]))
        b = np.zeros((3, 12))
        b[0, 0::2] = grad[0]
        b[1, 1::2] = grad[1]
        b[2, 0::2] = grad[1]
        b[2, 1::2] = grad[0]
        k += b.T @ D @ b * np.linalg.det(jac) * w * T
    return k

def mesh(length, height, nx, ny):
    pts, index = [], {}
    def node(x, y):
        key = (round(x * 1e9), round(y * 1e9))
        if key not in index:
            index[key] = len(pts)
            pts.append((x, y))
        return index[key]
    elems = []
    dx, dy = length / nx, height / ny
    for i in range(nx):
        for j in range(ny):
            x0, y0 = i * dx, j * dy
            for tri in (((0, 0), (1, 0), (1, 1)), ((0, 0), (1, 1), (0, 1))):
                c = [(x0 + a * dx, y0 + b * dy) for a, b in tri]
                m = [((c[0][0] + c[1][0]) / 2, (c[0][1] + c[1][1]) / 2), ((c[1][0] + c[2][0]) / 2, (c[1][1] + c[2][1]) / 2), ((c[2][0] + c[0][0]) / 2, (c[2][1] + c[0][1]) / 2)]
                elems.append([node(*p) for p in c + m])
    return np.array(pts), elems

def solve(length, height, nx, ny, fixed, traction):
    pts, elems = mesh(length, height, nx, ny)
    n = len(pts)
    k = np.zeros((2 * n, 2 * n))
    for el in elems:
        ke = stiffness(pts[el])
        dofs = np.array([[2 * a, 2 * a + 1] for a in el]).ravel()
        k[np.ix_(dofs, dofs)] += ke
    f = np.zeros(2 * n)
    right = sorted((i for i in range(n) if abs(pts[i][0] - length) < 1e-9), key=lambda i: pts[i][1])
    for a in range(0, len(right) - 2, 2):
        h = pts[right[a + 2]][1] - pts[right[a]][1]
        for off, share in ((0, 1 / 6), (1, 4 / 6), (2, 1 / 6)):
            f[2 * right[a + off]] += traction[0] * h * share
            f[2 * right[a + off] + 1] += traction[1] * h * share
    left = sorted((i for i in range(n) if abs(pts[i][0]) < 1e-9), key=lambda i: pts[i][1])
    constrained = [2 * i + d for i in left for d in fixed]
    free = np.setdiff1d(np.arange(2 * n), constrained)
    u = np.zeros(2 * n)
    u[free] = np.linalg.solve(k[np.ix_(free, free)], f[free])
    return pts, u, left, right

def cantilever():
    pts, u, left, right = solve(10.0, 1.0, 20, 2, (0, 1), (0.0, -1.0))
    tip = next(i for i in range(len(pts)) if abs(pts[i][0] - 10.0) < 1e-9 and abs(pts[i][1] - 0.5) < 1e-9)
    inertia, area = T * 1.0**3 / 12, T * 1.0
    timoshenko = -(10.0**3 / (3 * E * inertia) + 10.0 / ((5 / 6) * (E / 2.6) * area))
    value = u[2 * tip + 1]
    print(f"cantilever: tip {value:.4f} Timoshenko {timoshenko:.4f} error {abs(value - timoshenko) / abs(timoshenko):.4%}")
    assert abs(value - timoshenko) / abs(timoshenko) < 0.02
    return value

def spring_plate():
    length, height, k_per_length = 4.0, 2.0, 50.0
    sigma = 1.0 / T
    pts, u, left, right = solve_pinned(length, height, 8, 4, k_per_length)
    expected_left = 1.0 * height / (k_per_length * height)
    expected_right = expected_left + sigma / E * length
    print(f"spring plate: left {np.min([u[2 * i] for i in left]):.8f}..{np.max([u[2 * i] for i in left]):.8f} expected {expected_left:.8f}; right {np.min([u[2 * i] for i in right]):.8f} expected {expected_right:.8f}")
    assert np.allclose([u[2 * i] for i in left], expected_left, rtol=1e-8)
    assert np.allclose([u[2 * i] for i in right], expected_right, rtol=1e-8)

def solve_pinned(length, height, nx, ny, k_per_length):
    pts, elems = mesh(length, height, nx, ny)
    n = len(pts)
    k = np.zeros((2 * n, 2 * n))
    for el in elems:
        ke = stiffness(pts[el])
        dofs = np.array([[2 * a, 2 * a + 1] for a in el]).ravel()
        k[np.ix_(dofs, dofs)] += ke
    f = np.zeros(2 * n)
    right = sorted((i for i in range(n) if abs(pts[i][0] - length) < 1e-9), key=lambda i: pts[i][1])
    left = sorted((i for i in range(n) if abs(pts[i][0]) < 1e-9), key=lambda i: pts[i][1])
    for line, factor, add_force in ((right, 1.0, True), (left, k_per_length, False)):
        for a in range(0, len(line) - 2, 2):
            h = pts[line[a + 2]][1] - pts[line[a]][1]
            for off, share in ((0, 1 / 6), (1, 4 / 6), (2, 1 / 6)):
                if add_force:
                    f[2 * line[a + off]] += 1.0 * h * share
                else:
                    k[2 * line[a + off], 2 * line[a + off]] += factor * h * share
    pin = 2 * left[0] + 1
    free = np.setdiff1d(np.arange(2 * n), [pin])
    u = np.zeros(2 * n)
    u[free] = np.linalg.solve(k[np.ix_(free, free)], f[free])
    return pts, u, left, right

if __name__ == "__main__":
    cantilever()
    spring_plate()
