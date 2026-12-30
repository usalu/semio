# iOS topology

The native topology opens on power wiring and switches to mesh in the same navigation stack. Power wiring groups every outlet by its physical device and shows declared and inferred links with distinct stroke patterns and text. Unassigned channels and machines without an outlet remain visible. Measured load totals the current readings supplied by the snapshot. Expanding a branch presents its observation and a link to the connected machine when present.

The mesh graph starts at the reported coordinator and gives each peer a branch. Probe results represent the last recorded check, with passed, failed and unprobed states. The inspector shows the reported source, destination and observation time. Both graphs support English and German, VoiceOver labels, and a vertical branch layout at accessibility text sizes.

The power wiring and mesh views each include a native force-directed graph with draggable vertices. The graph connects outlets to devices and shows the coordinator's observed links to mesh peers. Selecting a graph vertex uses the existing channel or probe inspector, or opens the coordinator's machine detail. Vertices have labeled controls in English and German, and the graph shares the topology panels' borders and colors. Its layout recalculates when membership, links, or available width changes. Manual positions can be reset.

The Swift compiler built the iOS simulator app for arm64 and x86_64. The Node reference matched the shared fleet power fixture. The language-independent scenarios in `ios-topology.feature` cover branch inspection, missing probe data, VoiceOver, and graph drag and reset. Simulator interaction and VoiceOver speech are pending the app-level check.
