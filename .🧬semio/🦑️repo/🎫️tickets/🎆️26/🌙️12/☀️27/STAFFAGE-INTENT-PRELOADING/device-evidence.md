# Physical device and runtime evidence

On 2026-12-27, `xcrun devicectl list devices` failed because devicectl is unavailable; `adb devices -l` failed because adb is not installed; `system_profiler SPUSBDataType` returned no USB device entries. These observations do not exclude wireless devices. No physical phone was available through the tested interfaces, and no new hardware timing was recorded.

The staged release report records Chromium and WebKit desktop-hosted touch emulation and functionality, not physical-device performance. The final JavaScript entry is 2.45 MB (approximately 720 KB gzip), and physical hardware and wider performance coverage remain open. No startup or interaction latency targets or measurements are established by that report.

Next evidence: use an actual iPhone Safari and Android Chrome on representative hardware against the exact staged candidate; capture cold and warm startup, tap-to-visible detail and 3D, scene manipulation responsiveness, export duration, peak memory and failure behavior under a constrained network. Record device and OS versions, candidate digest, network conditions, sample counts and timing percentiles. Desktop browser emulation cannot substitute for those measurements.
