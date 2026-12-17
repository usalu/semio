# Held Overlay Progress

At 23:59:57 UTC, fifth owner PID 94520 was live with 79.5% sampled CPU and a live child. Its log had moved from `playground:overlay-copy` to `playground:overlay-proof`; the copy progress reached 108.9 seconds and the observed proof reached 39.1 seconds. Six earlier exact held-owner logs contained neither stage, so they do not supply a comparable duration baseline. CPU and elapsed time are not completion estimates.

The materializer emits copy start, periodic progress after a configured number of copied entries, and copy finish, then starts snapshot verification. Its proof progress is driven by verified file-count callbacks, but the reported activity contains elapsed time rather than the file count; generic `remains active` messages are heartbeats. The later retained-overlay recheck validates the live issued custody, overlay directory inode and held snapshot digest before and after the consumer. No owner or process was changed.
