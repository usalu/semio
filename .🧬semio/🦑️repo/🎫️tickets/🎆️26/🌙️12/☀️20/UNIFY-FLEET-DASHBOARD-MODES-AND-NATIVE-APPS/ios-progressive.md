# iPhone dashboard inspection

The native dashboard opens on a fleet overview. A reporting strip and a meter strip show coverage, with direct links to the filtered machine index and outlet wiring. The live load sums all fresh Shelly readings, including unassigned channels. The power plot instead sums values attributed to machines with observations, so the two totals can differ. The CPU and memory traces use each contributing machine's latest reading per minute to avoid weighting frequent reporters more heavily. Scrubbing the plot reveals the timestamp and number of contributors. Machine history uses individual samples.

The four destinations are Overview, Machines, Topology and Events. Machine details open from the index, high CPU ranking, graph inspectors and event rows. The terminal shortcut jumps to controls on eligible live machines. Destructive actions use confirmations. Archived, disconnected and discovered-only machines have no active command panel. The historical time selector stays available in the header. Preferences offer English, German and system, light or dark appearance. Fonts and emblem are bundled directly from the framework's canonical assets.

## Evidence

- Xcode 27.3 built the simulator app and unsigned iPhone release binary. The release includes the canonical resources and excludes the simulator session bootstrap.
- The Swift contract and independent D3 aggregation passed on the same JSON fixture, including zero and missing values, multiple samples per worker, and exclusion of future data.
- The installed app ran in the Semio Fleet iPhone 18 Pro simulator on iOS 27.3 with the live loopback dashboard. An XCUITest session opened the four views, changed metrics and theme, entered a historical snapshot, returned to live, opened the local machine and its command panel, expanded an outlet and switched to recorded mesh checks. Visual review covered both appearances and the graph inspectors.
- No machine action, power switch or prompt was executed by UI testing. Physical iPhone installation, VoiceOver use and device signing were not tested.
- The final XCUITest passed in 59 seconds. It also checked the disabled prompt and start-server buttons before input and exercised the memory sort. The sorted rows displayed memory percentages and memory trends. The test returned to Overview. Rebuild and reconnect with the ticket launch-ios.py using the live dashboard, then run the independent ios-ui/FleetUITests.xcodeproj scheme on the same simulator with parallel testing disabled. The live test expects the local machine g1-m03.
