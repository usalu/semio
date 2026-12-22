# Worksheet matrix functions

MDETERM, MINVERSE, MMULT and MUNIT share bounded matrix operations with partial pivoting, finite-result checks, dimension validation and charged evaluation work. Each axis is limited to 64; larger requests return unsupported rather than run unbounded work. MINVERSE, MMULT and MUNIT use the existing explicit array owner; MDETERM returns a scalar and retains ordinary reference dependency tracking.

The schema fixture covers normal, pivoting, singular, nonnumeric and incompatible-dimension cases. NumPy independently verified seven matrix results or failures; LibreOffice agreed on nine shared XLSX results. LibreOffice returns #VALUE! for singular MINVERSE while Excel documents #NUM!, so that case follows Excel and is excluded from the LibreOffice comparison. A standalone Rust harness compiled and passed on the actual numeric core. Full integration tests are queued by the main worker.
