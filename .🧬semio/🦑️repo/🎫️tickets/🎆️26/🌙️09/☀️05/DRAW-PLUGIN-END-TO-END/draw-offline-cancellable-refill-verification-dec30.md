# Draw offline download cancellation and resume

The launcher now offers Cancel while the release worker is preparing offline files. This pauses the single offline refill shared by the worker’s tabs. It offers Resume offline download after the pause. A reconnect notification cannot restart that paused refill. An explicit resume can wait for cancellation to settle. The pause belongs to the currently running worker; it is not a permanent browser setting.

Cancelling removes the offline refill’s subscription to shared transfers. It aborts a background-only transfer but leaves a transfer alive when a foreground editor request still needs it. Verified bytes in the cache can be reused on resume. A cache write already submitted by the browser may finish. Pending progress from the cancelled run cannot announce readiness.

The neutral worker fixture mounts the actual service-worker and downloader source. It holds a shared foreground asset and a background-only asset, then checks Cancel and Resume on both sides of the acknowledgement. It checks foreground bytes, exact fetch counts, and that only the finished refill announces readiness. The mounted launcher fixture exercises the localized action buttons and verifies the pause and resume messages. The worker now announces a network refill as soon as its first request starts, so Cancel is available even if no response bytes have arrived. This ordering is checked before either held transfer is released. The complete launcher and worker suite passed 124 of 124 across 25 files. Controlled Vite staging and digest-pinned promotion verified the fixture’s installed bytes.

The native descriptor, Vite release and Chromium storage runs remain live in capacity admission. The current Vite release artifact has no fresh source receipt; the Pages checkout still contains the prior preview.

Final launcher/worker run: `20261230T024616044Z-6764-miocjk`. Final Vite fixture stage, pinned promotion and installed-byte verification: `20261230T024639317Z-21130-kuoaa7`. The real Pages receipt still reports preview; release and browser-storage jobs are running/unverified.
