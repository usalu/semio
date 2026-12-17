"""🧮️ Solve the axial and transverse periodic spring systems with NumPy finite differences."""

import json
from pathlib import Path
import sys

import numpy as np


def periodic_operators(points, wavelength):
    step = wavelength / points
    identity = np.eye(points)
    forward = np.roll(identity, 1, axis=1)
    backward = np.roll(identity, -1, axis=1)
    first = (forward - backward) / (2 * step)
    second = (forward - 2 * identity + backward) / step**2
    return first, second, identity


def solve_case(case, axis, points):
    first, second, identity = periodic_operators(points, case["wavelength"])
    amplitude = case["amplitude"]
    ground = amplitude * np.sin(2 * np.pi * np.arange(points) / points)
    stiffness = case["soil"]
    if axis == "axial":
        matrix = stiffness * identity - case["rigidity"] * second
    else:
        matrix = stiffness * identity + case["modulus"] * case["section_moment"] * (second @ second)
    displacement = np.linalg.solve(matrix, stiffness * ground)
    np.testing.assert_allclose(matrix @ displacement, stiffness * ground, rtol=2e-7, atol=2e-7)
    if amplitude == 0.0:
        np.testing.assert_array_equal(displacement, np.zeros(points))
        return 0.0
    transfer = np.max(np.abs(displacement)) / amplitude
    slip = np.max(np.abs(ground - displacement))
    if axis == "axial":
        result = np.array([transfer, np.max(np.abs(first @ displacement)), slip])
        expected = np.array([case["transfer"], case["strain"], case["slip"]])
    else:
        curvature = np.max(np.abs(second @ displacement))
        result = np.array([transfer, curvature, curvature * case["fibre_distance"], slip])
        expected = np.array([case["transfer"], case["curvature"], case["strain"], case["slip"]])
    return np.max(np.abs(result - expected) / expected)


def run(axis, path):
    cases = json.loads(path.read_text())
    qualified = [case for case in cases if case["transfer"] is not None]
    for case in qualified:
        errors = [solve_case(case, axis, points) for points in (32, 64, 128)]
        assert errors[-1] < 9e-4, (axis, case["name"], errors)
        if errors[0] > 1e-9:
            assert errors[1] < 0.3 * errors[0] and errors[2] < 0.3 * errors[1], (axis, case["name"], errors)

    print(f"{len(qualified)} {axis} cases solved with 32, 64 and 128 periodic finite-difference points")


run("axial", Path(sys.argv[1]))
run("transverse", Path(sys.argv[2]))
