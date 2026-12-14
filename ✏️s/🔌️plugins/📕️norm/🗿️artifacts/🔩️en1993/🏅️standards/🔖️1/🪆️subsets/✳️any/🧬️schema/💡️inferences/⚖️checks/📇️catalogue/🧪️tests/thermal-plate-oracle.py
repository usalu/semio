"""🌡️ Independent SciPy reference for the uniform-y VMFL050 neutral fixture."""
import json
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp

fixture = json.loads(Path(__file__).with_name("thermal-plate.json").read_text(encoding="utf-8"))
n = 200
dx = fixture["width"] / n
rho_c = fixture["density"] * fixture["capacity"]
k = fixture["conductivity"]
q_left, q_right, _, _ = fixture["flux"]

def derivative(_time, temperature):
    """🌡️ Cell-centred one-dimensional energy balance with independent stiff integration."""
    face = -k * np.diff(temperature) / dx
    return np.diff(np.concatenate(([q_left], face, [-q_right]))) * (-1.0 / (rho_c * dx))

solution = solve_ivp(derivative, (0.0, fixture["duration"]), np.full(n, fixture["initial"]), method="BDF", rtol=1e-8, atol=1e-8)
if not solution.success:
    raise RuntimeError(solution.message)
temperature = solution.y[:, -1]
for point in fixture["points"]:
    x = point["x"]
    value = np.interp(x, (np.arange(n) + 0.5) * dx, temperature)
    if x < dx / 2:
        value += q_left * (dx / 2 - x) / k
    if abs(value - point["fluent"]) >= point["tolerance"]:
        raise AssertionError((x, value, point["fluent"]))
    print(json.dumps({"x": x, "temperatureK": value}))


reference = fixture["two_dimensional"]
alpha = reference["conductivity"] / (reference["density"] * reference["capacity"])
numbers = np.arange(1, 1001, dtype=float)
def axis_temperature(length, position, flux):
    """🌡️ Independent Fourier solution for an insulated far face and a constant near-face flux."""
    decay = np.exp(-alpha * (numbers * np.pi / length) ** 2 * reference["duration"])
    series = np.sum(np.cos(numbers * np.pi * position / length) * decay / numbers**2)
    return flux * reference["duration"] / (reference["density"] * reference["capacity"] * length) + flux / reference["conductivity"] * (length / 3 - position + position**2 / (2 * length) - 2 * length / np.pi**2 * series)
value = reference["initial"] + axis_temperature(reference["width"], reference["x"], reference["flux"][0]) + axis_temperature(reference["height"], reference["y"], reference["flux"][2])
assert abs(value - reference["temperature"]) < 1e-10
print(json.dumps({"twoDimensionalTemperatureK": value}))
