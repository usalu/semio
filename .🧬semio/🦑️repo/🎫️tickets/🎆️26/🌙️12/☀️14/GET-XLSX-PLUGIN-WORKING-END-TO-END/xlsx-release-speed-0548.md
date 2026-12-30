# XLSX candidate benchmark

The release benchmark uses the existing real-browser workload and binds it to the staged site's receipt both before and after the run. English and German each open 1,000-cell and 100,000-cell workbooks. A complete report requires 13 finite measurements per run for opening, first paint, key-to-paint, number and formula commits, recalculation, scrolling, and save initiation through download.

The validation fixture accepted the 52 expected measurements and rejected five invalid reports in `20261228T054633326Z-33913-wrjzid`. An independent Python check matched the declared measurements to all 13 timing sites in the existing journey in `20261228T054756873Z-36208-h7kjuh`. The real runner refused a malformed receipt at startup in `20261228T054805334Z-36453-3nfg4o`.

The fresh release timings remain pending. The report records elapsed times and worker activity for diagnosis. Its completion condition concerns evidence coverage and does not assign a latency budget before a baseline is measured.

Run with `repo tools exec --light bun -- <ticket>/xlsx-release-speed.ts <candidate-url> <ticket-generated-output> <receipt-sha256>` after the candidate is served.

## Published build comparison, December 28 07:12 UTC

The December 25 Pages receipt completed 36 measurements across English and German workbooks at 1,000 and 100,000 cells. Opening took 1.18–1.42 seconds at 1,000 cells and 7.57–9.32 seconds at 100,000 cells. Key-to-paint took 27–60 ms. The first formula commit took 2.30–3.02 seconds. The 100-row sum took 298–743 ms across the focused replay and the four comparison runs.

The first paint probe could keep watching an element removed by the renderer. The probe now tests the current cell at the same live worksheet address, ignores hidden decoration, and measures the browser frame that shows the expected value. Two English and German worksheet row replacements passed using pulse timing and Playwright's independent accessibility snapshot in `20261228T070132194Z-91873-u1npil`. All 13 measurement sites still match the manifest in `20261228T070103801Z-90727-3p2d9h`.

The old build could not measure worksheet scrolling. Its internal scroller grew to a 3,024-pixel content height inside a 916-pixel window. The wheel moved the outer window's chrome by 99 pixels while the internal scroll offset stayed at zero. This was reproduced from actual Chromium layout in `20261228T070836144Z-5776-fuzvpu`.

The current renderer's framed growing vertical stacks no longer force min-content height, so the table can shrink to the available viewport and own the scrolling. Its actual React frame reproduced the problem in `20261228T071148445Z-12810-4436ui`. After the repair Chromium passed both growing viewport cases and the natural-height control case in `20261228T071211121Z-13492-fyytmq`. The current grid also passed all 38 renderer tests in `20261228T071211121Z-13491-ai6dur` and the browser import closure had no faults in `20261228T071211119Z-13493-x9j05h`. The benchmark requires the actual worksheet scroller and visible row positions to advance instead of counting outer chrome movement.

The old English first-formula run emitted 828–982 worker messages at the two workbook sizes, including 624–732 original-turn receipts. No main-thread long task was observed in those samples. This is a measurement of the December 25 build and provides a comparison for the fresh candidate's worker timeline.
