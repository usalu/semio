# Native Dashboard Topology

The iOS and Android topology tabs show outlets under their associated machine and list the remaining outlets in an unassigned section. Each outlet shows its device and channel, reported switch state and wattage, freshness, association source, observer, and observation time where available. Fresh zero watts and a fresh off state remain visible. Missing or stale measurements display as unknown. Both interfaces localize the topology in English and German.

Discovered machines carry an explicit status. The native apps hide machine controls when the live node cannot receive commands and recheck the selected node against the latest live state before sending a command.

## Verification

- The Swift contract executable and the Kotlin JUnit contract passed against the same JSON input and expected output. The fixture covers declared and inferred association, a fresh off outlet at zero watts, suppression of stale values, an unassigned outlet, and discovery-only command eligibility. The Kotlin test used the project's third-party org.json library.
- The Android application Kotlin sources compiled against the Android 15 API classes. This check covered application code without APK packaging or device execution.
- The SwiftUI source type-checked against the available macOS SwiftUI SDK using a test-local stand-in for the State property wrapper because this host has Command Line Tools without the Xcode SwiftUI macro plugin. The original source was used for the Swift contract. An iOS Simulator build still requires Xcode.
- The two repo test commands were queued for host build capacity. The contract and source checks used disposable toolchains and output paths in the ticket.
