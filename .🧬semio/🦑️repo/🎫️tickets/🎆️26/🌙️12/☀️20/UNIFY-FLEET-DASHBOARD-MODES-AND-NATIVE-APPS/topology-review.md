# Fleet topology review

The running dashboard at http://127.0.0.1:7820/#view=topology now projects the mounted fleet store and shared registry into the same kernel as authenticated dashboard peers. The original implementation enumerated only the console and explicit peers. A second issue came from applying a worker-only identity filter to the server. Machines that publish host telemetry can now report even without a scheduler heartbeat.

## Live comparison

The browser matched all 23 origin directories and all 23 outlet channels across eight Shelly devices. At verification time 18 machines were reporting, 20 mesh checks were available, and 22 outlets had fresh readings. Four channels had declared assignments, 14 had inferred assignments and five were unassigned. These counts change as observers publish. A failed or old mesh check is not proof of present reachability. An inferred association is not a verified cable connection.

The web view separates power connections from recorded mesh checks. Solid lines indicate declared power links and dashed lines indicate inferred associations. The inspector includes source and observation time. Unassigned outlets and machines without an outlet remain visible. Missing readings do not count as zero. Store discovery is read-only. Remote control requires an authenticated dashboard peer. No physical outlet was switched or machine restarted.

## Checks

- All 24 dashboard Rust tests passed. The Shelly projector and JavaScript reference matched the common fixture.
- Ajv checked the state contract, server identity, host-only telemetry, roster membership, stale measurements and isolation. The isolated peer integration exercised authentication, viewer scope, outage, history, commands, development servers and CLI.
- Chromium checked the served topology, recording counts against the live inventory, opening both graphs and an inferred link, English and German, desktop and narrow dark mode, read-only machine detail, and historical replay without future data. The separate dashboard workflow and terminal checks passed.
- The production CLI state decoded through the Swift model with 23 machines and 23 outlets. The macOS SwiftUI preview was rebuilt and opened at topology. Swift and Kotlin contract checks passed and Android sources compiled against API 35. Native iOS Simulator execution and Android device execution were unavailable.
- The new topology journal starts with the first fleet observation. It does not reconstruct earlier wiring from current assignments.
