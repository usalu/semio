"""📐 Independently verify paired statistics with NumPy and SciPy."""
import numpy as np
from scipy.stats import linregress, pearsonr

x = np.array([1.0, 2.0, 3.0])
y = np.array([2.0, 4.0, 8.0])
r = linregress(x, y)
assert np.isclose(pearsonr(x, y).statistic, 6 / np.sqrt(2 * 56 / 3))
assert np.isclose(np.cov(x, y, ddof=0)[0, 1], 2)
assert np.isclose(np.cov(x, y, ddof=1)[0, 1], 3)
assert np.isclose(r.slope, 3)
assert np.isclose(r.intercept, -4 / 3)
assert np.isclose(r.rvalue ** 2, 27 / 28)
assert np.isclose(np.sqrt(np.sum((y - (r.intercept + r.slope * x)) ** 2) / (len(x) - 2)), np.sqrt(2 / 3))
assert np.isclose(r.intercept + r.slope * 4, 32 / 3)
x += 1e12
y += 1e12
r = linregress(x, y)
assert np.isclose(r.slope, 3)
assert np.isclose(np.cov(x, y, ddof=1)[0, 1], 3)
assert abs((y.mean() + r.slope * (1e12 + 4 - x.mean())) - 1000000000010.6666) < 0.001
