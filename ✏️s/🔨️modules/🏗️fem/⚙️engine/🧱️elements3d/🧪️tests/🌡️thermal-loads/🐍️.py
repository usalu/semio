"""🌡️ Independent NumPy oracle of the Tet4 thermal loads, thermal-free stress, consistent face loads and point loads: prints the Rust constants of `🦀️.rs` in this folder."""

import numpy as np

POSITIONS = np.array([[0.0, 0.0, 0.0], [1.0, 0.1, 0.0], [0.2, 1.1, 0.1], [0.1, 0.2, 0.9]])
E, NU, STRAIN = 30e9, 0.2, 5e-4
DISPLACEMENT = np.array([1e-4, -2e-4, 3e-4, 5e-4, 1e-4, -2e-4, -1e-4, 4e-4, 2e-4, 3e-4, -3e-4, 1e-4])
TRACTION = np.array([3e3, -2e3, 5e3])
FACE = (1, 2, 3)
POINT = np.array([0.3, 0.3, 0.2])
FORCE = np.array([10.0, -20.0, 30.0])


def matrices():
    """📐️ Volume, shape gradients, strain matrix and constitutive matrix of the linear tetrahedron through a direct solve of the nodal basis."""
    homogeneous = np.hstack([np.ones((4, 1)), POSITIONS])
    gradients = np.linalg.inv(homogeneous)[1:, :].T
    volume = abs(np.linalg.det(homogeneous)) / 6.0
    b = np.zeros((6, 12))
    for node, (gx, gy, gz) in enumerate(gradients):
        c = 3 * node
        b[0, c], b[1, c + 1], b[2, c + 2] = gx, gy, gz
        b[3, c], b[3, c + 1] = gy, gx
        b[4, c + 1], b[4, c + 2] = gz, gy
        b[5, c], b[5, c + 2] = gz, gx
    s = E / ((1 + NU) * (1 - 2 * NU))
    d = np.zeros((6, 6))
    d[:3, :3] = s * NU
    d[np.arange(3), np.arange(3)] = s * (1 - NU)
    d[np.arange(3, 6), np.arange(3, 6)] = s * (1 - 2 * NU) / 2
    return volume, gradients, b, d, homogeneous


def rust(name, values):
    return f"const {name}: [f64; {len(values)}] = [{', '.join(repr(float(v)) for v in values)}];"


volume, gradients, b, d, homogeneous = matrices()
epsilon0 = STRAIN * np.array([1, 1, 1, 0, 0, 0])
thermal_loads = volume * b.T @ d @ epsilon0
stress = d @ (b @ DISPLACEMENT - epsilon0)
a, bb, c = (POSITIONS[i] for i in FACE)
area = np.linalg.norm(np.cross(bb - a, c - a)) / 2
face_loads = np.zeros(12)
for node in FACE:
    face_loads[3 * node:3 * node + 3] = area * TRACTION / 3
weights = np.linalg.solve(homogeneous.T, np.concatenate([[1.0], POINT]))
point_loads = np.concatenate([w * FORCE for w in weights])
print(rust("THERMAL_LOADS", thermal_loads))
print(rust("STRESS", stress))
print(rust("FACE_LOADS", face_loads))
print(rust("POINT_LOADS", point_loads))
