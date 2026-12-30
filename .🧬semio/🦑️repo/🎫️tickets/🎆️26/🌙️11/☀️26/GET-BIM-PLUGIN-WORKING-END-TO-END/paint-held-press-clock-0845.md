# Paint held-input timing

The batch renderer run `20261228T084125734Z-27351-9p8au3` missed the second delivered press in the unfocused-primary Paint2d test. That test passed in isolation and the full navigator file passed 22/22 on the original code (`20261228T084242609Z-30570-g2xw3s`, `20261228T084301944Z-31201-64e1q3`), so the original failure's cause is not established.

The Paint held-press owner did have a separate reproducible timing defect: it counted each timer callback as 16 ms, so a delayed callback postponed its documented 750 ms resynchronization by the scheduler's delay. It now measures monotonic elapsed time from the held press and from each subsequent notification. A fake-timer regression failed before the change in `20261228T084358403Z-33803-9sfgy3`; that test and the originally reported press test passed together afterward in `20261228T084556150Z-39173-8ymhrb`.

The post-change full navigator file run `20261228T084426173Z-35277-hoxm28` timed out after 21.9 seconds in the originally reported test against a 5-second timeout and then had two cascading cleanup failures. Thus the focused post-change results are clean, but a post-change full-file pass and browser verification remain outstanding. No shared ShellHost held-controls file was edited.
