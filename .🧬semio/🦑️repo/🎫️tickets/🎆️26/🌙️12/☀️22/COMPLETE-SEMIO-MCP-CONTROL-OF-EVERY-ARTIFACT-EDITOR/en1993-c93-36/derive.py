"""Independent derivation of the EN 1993-1-2:2005 case C93-36 and of the critical-temperature cases from the clauses alone (standard library only)."""
import math

RHO = 7850.0
TABLE = [(20, 1, 1, 1), (100, 1, 1, 1), (200, 1, .807, .9), (300, 1, .613, .8), (400, 1, .42, .7), (500, .78, .36, .6), (600, .47, .18, .31),
         (700, .23, .075, .13), (800, .11, .05, .09), (900, .06, .0375, .0675), (1000, .04, .025, .045), (1100, .02, .0125, .0225), (1200, 0, 0, 0)]


def factor(theta, column):
    for low, high in zip(TABLE, TABLE[1:]):
        if low[0] <= theta <= high[0]:
            return low[column] + (theta - low[0]) / (high[0] - low[0]) * (high[column] - low[column])
    raise ValueError(theta)


def specific_heat(t):
    if t < 600: return 425 + 7.73e-1 * t - 1.69e-3 * t ** 2 + 2.22e-6 * t ** 3
    if t < 735: return 666 + 13002 / (738 - t)
    if t < 900: return 545 + 17820 / (t - 731)
    return 650.0


def elongation(t):
    if t < 750: return 1.2e-5 * t + 0.4e-8 * t ** 2 - 2.416e-4
    return 1.1e-2 if t <= 860 else 2e-5 * t - 6.2e-3


def stress(strain, e, fp, fy):
    if strain <= fp / e: return e * strain
    if strain >= 0.02 or fy == fp: return min(fy, e * strain)
    span = 0.02 - fp / e
    c = (fy - fp) ** 2 / (span * e - 2 * (fy - fp))
    a = math.sqrt(span * (span + c / e))
    b = math.sqrt(c * span * e + c * c)
    return fp - c + b / a * math.sqrt(a * a - (0.02 - strain) ** 2)


def equilibrium(theta, length, area, spring, e20, fy20):
    e, fp, fy = factor(theta, 3) * e20, factor(theta, 2) * fy20, factor(theta, 1) * fy20
    free = elongation(theta) * length
    low, high = 0.0, free
    for _ in range(200):
        u = (low + high) / 2
        low, high = (u, high) if stress(max(elongation(theta) - u / length, 0.0), e, fp, fy) * area > spring * u else (low, u)
    return spring * low, spring * low / area, low


def derive(flux=10000.0, section=100.0, duration=1800.0, length=3.0, area=0.012, spring=3e8, e20=210e9, fy20=355e6):
    time, theta, peak = 0.0, 20.0, (0.0, 0.0, 0.0, 0.0)
    while time < duration:
        step = min(5.0, duration - time)
        rise = section * flux / (specific_heat(theta) * RHO)
        assert 2 <= rise * 60 <= 50, rise * 60
        theta += rise * step
        time += step
        force, sigma, u = equilibrium(theta, length, area, spring, e20, fy20)
        if force > peak[0]: peak = (force, time, sigma, u)
    return theta, peak


def enthalpy_temperature(flux=10000.0, section=100.0, duration=1800.0, slices=200000):
    """Cross-check of the end temperature: integrate c_a dθ until it matches the received heat per mass."""
    target, theta, heat, step = flux * section * duration / RHO, 20.0, 0.0, 1180.0 / slices
    while heat < target:
        heat += specific_heat(theta + step / 2) * step
        theta += step
    return theta


def critical_temperature(mu0):
    """Eq. (4.22), °C."""
    return 39.19 * math.log(1 / (0.9674 * mu0 ** 3.833) - 1) + 482


def unprotected_temperature(minutes, section, shadow=1.0, emissivity=0.7, step=5.0):
    """Eq. (4.25) against ISO 834, °C."""
    time, theta = 0.0, 20.0
    while time < minutes * 60 - 1e-9:
        gas = 20 + 345 * math.log10(8 * time / 60 + 1)
        flux = 25 * (gas - theta) + emissivity * 5.67e-8 * ((gas + 273) ** 4 - (theta + 273) ** 4)
        theta += max(shadow * section / (specific_heat(theta) * RHO) * flux * step, 0)
        time += step
    return theta


def critical_temperature_cases():
    """The quantities are absolute temperatures (K); the utilisation is their ratio, not the ratio of the °C numbers."""
    rows = [("C93-13", unprotected_temperature(30, 200.0), critical_temperature(200000 / 600000))]
    rows += [(f"theta check mu0={mu0} design={design}", float(design), critical_temperature(mu0)) for mu0, design in ((0.5, 750), (0.5, 450))]
    for name, demand, capacity in rows:
        kelvin = (demand + 273.15) / (capacity + 273.15)
        print(f"{name}: demand {demand + 273.15!r} K, capacity {capacity + 273.15!r} K, utilisation {kelvin!r} (°C ratio {demand / capacity!r})")


if __name__ == "__main__":
    end, (force, time, sigma, u) = derive()
    print(f"end temperature {end!r} °C (enthalpy integral {enthalpy_temperature():.3f})")
    print(f"peak force {force!r} N at {time!r} s, stress {sigma!r} Pa, displacement {u!r} m")
    critical_temperature_cases()
