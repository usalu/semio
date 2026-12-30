"""🧭️ Check native departure energies with independent NumPy vector geometry."""
import math
import subprocess
import sys
import numpy as np

lines = subprocess.check_output([sys.argv[1]], text=True).splitlines()
assert lines[0].startswith('cursor,')
source = np.array([2., 3., 1.])
axis = np.array([1., 0., 0.])
maximum = 0.0
orders = set()
for row in lines[2:]:
    order, distance, x, y, z, actual = row.split(',')
    order = int(order)
    orders.add(order)
    departure = np.array([float(x), float(y), float(z)]) - source
    cosine = np.dot(axis, departure) / np.linalg.norm(departure)
    gain = (0.505 + 0.495 * cosine) ** 2 / (0.505 ** 2 + 0.495 ** 2 / 3)
    expected = gain * 0.8 ** order / (4 * math.pi * max(0.1, float(distance)) ** 2)
    error = abs(float(actual) - expected)
    maximum = max(error, maximum)
    assert math.isclose(float(actual), expected, rel_tol=2e-12, abs_tol=1e-16), row
assert orders == {0, 1, 2}
mu, weights = np.polynomial.legendre.leggauss(8)
assert abs(np.dot(weights, (0.505 + 0.495 * mu) ** 2) / 2 / (0.505**2 + 0.495**2/3) - 1) < 1e-14
receiver = np.array([7.3, 6.1, 2.1])
dimensions = np.array([10., 8., 3.])
direct_distance = np.linalg.norm(receiver - source)
energy = []
elapsed = []
direct = []
for x in range(-7, 8):
    for y in range(-7, 8):
        for z in range(-7, 8):
            tile = np.array([x, y, z])
            order = abs(x) + abs(y) + abs(z)
            if order > 7:
                continue
            image = tile * dimensions + np.where(tile % 2 == 0, source, dimensions - source)
            direction = (receiver - image) * np.where(tile % 2 == 0, 1, -1)
            distance = np.linalg.norm(direction)
            cosine = np.dot(axis, direction) / distance
            gain = (0.505 + 0.495 * cosine) ** 2 / (0.505 ** 2 + 0.495 ** 2 / 3)
            energy.append(gain * 0.8 ** order / (4 * math.pi * max(.1, distance) ** 2))
            elapsed.append(max(0, (distance - direct_distance) / 343.0))
            direct.append(order == 0)
energy, elapsed, direct = np.array(energy), np.array(elapsed), np.array(direct)
early = elapsed <= 0.05
expected = [10 * np.log10(energy[direct].sum() / energy[~direct].sum()),
            10 * np.log10(energy[early].sum() / energy[~early].sum()),
            np.dot(energy, elapsed) / energy.sum()]
actual = [float(value) for value in lines[1].split(',')[1:]]
assert np.allclose(actual, expected, rtol=2e-12, atol=1e-12), (actual, expected)
print(f'NumPy {np.__version__}: {len(lines)-2} paths, {len(energy)} order-7 images; max path error {maximum:.3g}; sphere average 1; cursor {lines[0].split(",")[1]} bytes')
