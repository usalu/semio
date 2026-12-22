# Paired worksheet statistics

Implemented CORREL, PEARSON, COVARIANCE.P, COVARIANCE.S, COVAR, SLOPE, INTERCEPT, RSQ, STEYX, FORECAST and FORECAST.LINEAR through one bounded origin-centered online moments traversal. Numeric pairs participate only when both values are numeric; errors propagate. Unequal element counts return #N/A; equal-size differently-shaped references are conservative Unsupported, as shape behavior differs among spreadsheet engines. The traversal is capped at 100,000 positions and debits calculation work.

The neutral fixture covers positive and negative correlations, sample/population covariance, regression, sparse mixed values, errors and a 1e12 baseline; a separate test checks cache invalidation. NumPy and SciPy independently confirmed the representative numeric results, and LibreOffice agreed on 11 of 11 common reference cases. Rustfmt parsed the module, with formatting differences. Native test execution is coordinated separately.
