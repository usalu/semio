# Route timing from a keyed root joint

Authored travel now reads both pose-root movement and the measured displacement of a bounded prismatic root joint. The shared animation interpolation applies to the two channels, with the prismatic tangent bounds retained, then the existing route planner maps forward distance onto the curve. Unsupported lateral or changing-axis motion keeps the existing fallback. Explicit velocity, looping advance and manual timing keep their existing meaning. No catalog geometry or motion keys changed.

The new Cyclist regression first reported constant-speed fallback on the authored brake clip. The corrected route matches the evaluated rig root between keys. The live model composition holds the local bicycle-travel channel at the placement, and Three.js independently read the exported GLB placement track at the measured route distance. Manual timing remained linear. The three focused route, facing and locomotion suites passed 30 tests, and the separate real-shaped Cyclist GLB check passed.

Chromium phone-size and WebKit desktop-size Playground probes selected the braking clip halfway along the Cyclist's route without showing the constant-speed fallback message.

The sealed candidate reproduced the same authored braking workflow in Chromium at 390 CSS pixels and WebKit at 1,440 CSS pixels. The combined React typecheck and release export regressions passed.
