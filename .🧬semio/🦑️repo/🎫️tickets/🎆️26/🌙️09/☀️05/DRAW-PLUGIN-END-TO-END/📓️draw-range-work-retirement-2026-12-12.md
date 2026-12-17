# Draw Range Work Retirement

The isolated .cache/drwf/work.rs changes payment gating so business work respects cancellation and original retirement uses retirement_should_yield. The baseline Work stalled indefinitely when cancellation was set; the focused test failed on the baseline (20261212T112301681Z-33926-ggr76w) and all three passed on the candidate (20261212T112239974Z-33513-n8a5bo). The harness imports actual Work and text but uses explicit stand-ins for the SDK, source and worker; it is not a native integration test. The additional tests cover missing native window, unfunded admission, and original selection handoff.

The snapshot take spends a retained item; preceding metadata copy consumes zero items. A refused snapshot read may charge metadata copy without placement, so accounting is conservative rather than an exact physical receipt. No live source was changed.
