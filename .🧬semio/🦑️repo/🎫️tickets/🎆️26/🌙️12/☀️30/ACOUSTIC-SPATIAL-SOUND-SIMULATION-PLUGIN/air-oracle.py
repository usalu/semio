"""🌬️ Compare native air attenuation with Acoustic Toolbox ISO 9613-1."""
import importlib.metadata
import importlib.util
import math
import subprocess
import sys

path = importlib.metadata.distribution('acoustic-toolbox').locate_file('acoustic_toolbox/standards/iso_9613_1_1993.py')
spec = importlib.util.spec_from_file_location('independent_iso_9613_1', path)
iso = importlib.util.module_from_spec(spec)
spec.loader.exec_module(iso)
rows = subprocess.check_output([sys.argv[1]], text=True).splitlines()
maximum = 0.0
for row in rows:
    temperature, humidity, frequency, actual = map(float, row.split(','))
    temperature += 273.15
    pressure = 101.325
    vapor = iso.molar_concentration_water_vapour(humidity, iso.saturation_pressure(temperature), pressure)
    oxygen = iso.relaxation_frequency_oxygen(pressure, vapor)
    nitrogen = iso.relaxation_frequency_nitrogen(pressure, temperature, vapor)
    expected = iso.attenuation_coefficient(pressure, temperature, pressure, 293.15, nitrogen, oxygen, frequency)
    maximum = max(maximum, abs(actual-expected))
    assert math.isclose(actual, expected, rel_tol=1e-12, abs_tol=1e-15), (row, expected)
assert len(rows) == 30
print(f'Acoustic Toolbox {importlib.metadata.version("acoustic-toolbox")}: {len(rows)} coefficients agree; max difference {maximum:.3g} dB/m')
