"""📈️ Compare the native frequency response with NumPy's independent real FFT."""
import math
import subprocess
import sys
import numpy as np

lines = subprocess.check_output([sys.argv[1]], text=True).splitlines()
resolution = float(lines[0])
assert resolution == 48000 / 1024
left = np.array([((i * 37 % 101) - 50) / 53 for i in range(1000)])
right = np.array([((i * 29 % 97) - 48) / 51 for i in range(1000)])
spectra = [np.fft.rfft(channel, n=1024) for channel in (left, right)]
hz = np.fft.rfftfreq(1024, 1 / 48000)
maximum = 0.0
for line in lines[1:]:
    frequency, *actual = line.split(',')
    frequency = float(frequency)
    selected = (hz >= frequency / 2**(1/12)) & (hz < frequency * 2**(1/12)) & (hz > 0)
    for value, spectrum in zip(actual, spectra):
        power = np.mean(np.abs(spectrum[selected]) ** 2) if selected.any() else 0
        if power == 0:
            assert value == 'null'
        else:
            error = abs(float(value) - 10 * math.log10(power))
            maximum = max(maximum, error)
            assert error < 1e-8, (frequency, value, power, error)
print(f'NumPy {np.__version__}: {len(lines)-1} stereo bands, maximum difference {maximum:.3g} dB')
