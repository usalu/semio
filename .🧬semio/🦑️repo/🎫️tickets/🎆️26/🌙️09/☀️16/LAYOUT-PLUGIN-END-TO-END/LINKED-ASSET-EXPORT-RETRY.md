# Linked asset export retry

The journey asserted SVG Execute was enabled while the UI was still reading document values. Waiting for the button to become enabled fixes the race. Staged browser run 20261226T225815030Z-61831-16kirl passed, including SVG embedded PNG and color checks. No guest source change was needed.
