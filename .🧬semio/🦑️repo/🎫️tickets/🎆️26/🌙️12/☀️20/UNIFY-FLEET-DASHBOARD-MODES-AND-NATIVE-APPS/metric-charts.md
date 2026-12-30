# Dashboard metric charts

The chart plots only samples from machines in the active filter scope. Its bounds use the first and last observed readings with a minimum 60-second span. Gaps longer than 125 seconds split the line, leaving room for the fleet's roughly 60-second cadence and jitter. The horizontal axis uses actual timestamps, and the tooltip shows a machine's recorded reading and its local time to the second. The chart keeps peaks and troughs when reducing points to fit a narrower plot.

Legend buttons toggle individual machines and retain their state through data refreshes. The plot is keyboard focusable. Left and Right move along a machine's samples. Up and Down choose a visible machine and select the sample closest in time. Home and End move to the first and last sample, and Escape closes the tooltip. Focus and sample selection persist across same-view refreshes. A readings table remains available below the chart.

The Chromium fixture covers the keyboard controls, focus across background refresh, visibility toggles, cursor and touch input at desktop and mobile widths, separate segments across long interruptions, continued segments across a 65-second remote cadence, minimum-span positioning and metric and time-range selectors. See [check-charts.cjs](./check-charts.cjs).
