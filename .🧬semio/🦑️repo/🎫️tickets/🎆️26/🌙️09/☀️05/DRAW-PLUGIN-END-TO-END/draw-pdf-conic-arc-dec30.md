# Draw PDF conic paint on radius-corrected arcs

PDF.js rendered the authored arc as white throughout an 8 × 8 sample while the equivalent arc with explicit corrected radii was red. The original mesh ended before the visible portion because it used the smaller authored radii. Run 20261230T165410793Z-74471-0oze55 reproduces the mismatch.

The PDF writers now use the same path reach helper as EPS. It measures the radius from the corrected geometry used by the writers themselves and advances one segment per turn. Its cursor handles close, a new contour and a new paint pass without rereading the path. PDF.js renders all 64 affected pixels identically to the explicit-radius reference after the fix.

The PDF and shared geometry selection passed 15 tests and 296,094 assertions in 20261230T165735867Z-51899-vfwurk. The full run 20261230T165556031Z-14892-vo7sys passed 15 tests, including the new PDF.js regression. Its pre-existing PDFium test timed out because the repository-provisioned tool remained in host admission for 120 seconds. Native PDF and shared scope regression run 20261230T165642900Z-32840-bqmc13 has no result yet. Both release-source policy tests passed in 20261230T165631223Z-28025-9h6vt3 after adding the native PDF, EPS and shared geometry inputs.

The fleet audit found no eligible alternate route for the two pinned producers. Both hosts listed as free lacked execution data, and local producers were still waiting for capacity. The current Pages manifest identifies a preview.
