# Ordered lookup for interactive chart readouts

The mounted Canvas2dHost prepares each plot series once when its memoized metadata changes. It uses binary search for finite ascending coordinates and keeps source-order selection for unordered series. The same lookup drives mouse hover, touch selection and keyboard transitions between series. Equal-distance samples retain the earliest original index, including duplicate X coordinates and distances that round to the same floating-point value.

The neutral fixture records unordered metadata, ties around the target, duplicate endpoints, a finite extreme query and a 1,024-sample dense chart. The independent D3 first-minimum implementation verifies the selected index. The test verifies cross-series keyboard selection, too.

- Official renderer red run `20261230T182322974Z-71398-j3fa2j` passed three behavioral cases and failed the dense threshold. A single lookup read 2,047 coordinates against a ceiling of 50.
- Official renderer green run `20261230T182547542Z-78894-o111r5` passed all nine ordered-search and quiet-input tests.
- Run `20261230T182618722Z-80339-no6x4g` measured 1,024 coordinate reads in one-time preparation and 22 in each dense lookup for the documented target. The result still selected point 997. This is a count of coordinate reads in the mounted function, not a browser latency measurement.

The native release component and current Pages candidate are pending. The chart has not been exercised in a candidate browser for this change.

The combined mounted renderer run `20261230T182707598Z-82572-huswoi` passed 73 tests across ordered lookup, viewport placement, quiet input and the actual Canvas2dHost touch path.
