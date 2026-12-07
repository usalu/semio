# Raster Marquee Selection Intent

The observed `selectPixels` payload carried valid integer dimensions, but the dynamic browser pack encodes JavaScript numbers as F64. The native selection command admitted only unsigned DSL integer variants and refused the valid dimensions before starting its selection work.

The selection command now decodes extent fields through one local bounded integral numeric check for both admission and owned extraction. It retains the existing 0–16384 bounds and rejects fractions, nonfinite values, and nonnumeric fields. A language-neutral extent fixture is shared by the native action regression and an Ajv check of the actual React marquee payload against the selection schema.

A guest rebuild and live verification are required. The native companion `repo test-file` route exited without running tests because conditional source inclusion is unsupported; the combined test request timed out after 300 seconds. The separate React/Ajv selection suite passed all 55 tests, including the shared extent fixture and actual marquee payload schema check.
