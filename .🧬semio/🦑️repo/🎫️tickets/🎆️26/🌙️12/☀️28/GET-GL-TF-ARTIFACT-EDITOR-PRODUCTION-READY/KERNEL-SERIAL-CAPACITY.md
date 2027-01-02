# Kernel serial capacity observation

The active release log reached 476 processed units. Kernel received its 856 MB growth after 39 seconds; its subsequent 439 MB request timed out after one minute. The next native-build observation shows one unit running, rustc RSS 0.4 GiB, charged 1.1/1.1 GiB and admitted-wait 0 at 21.5 minutes. This demonstrates serial fallback started at that observation, not an idle hard queue. No worker transfer or intervention was established or attempted.
