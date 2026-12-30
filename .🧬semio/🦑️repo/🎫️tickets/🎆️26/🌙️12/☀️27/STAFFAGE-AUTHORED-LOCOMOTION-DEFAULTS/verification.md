# Authored locomotion defaults

`authoredSpeedMS` uses the magnitude of an explicit in-place planar velocity first, then explicit advance divided by duration. For a non-looping clip with no such metadata, `rootMotion: none`, and keys covering the clip endpoints, it uses the magnitude of the authored root x displacement divided by duration. It does not infer net travel from looping root oscillation, incomplete keys, invalid duration or missing poses. Unknown speed uses the neutral 1.4 m/s fallback without guessing a vehicle speed from its name.

`locomotionClip` keeps an explicit valid clip or pose choice. Otherwise it prefers authored moving loops, then the fastest authored traversal, and uses the existing name match only when no authored travel can be established. The parent waypoint-initialization work calls this selector and `naturalSpeedMS`.

The new language-agnostic scenarios and native Vitest tests use actual City Car, City Bus, Cyclist and Walking Commuter assets. They cross-check root endpoint displacement against the animation sampler and Three.js `NumberKeyframeTrack`, check explicit in-place priority, missing/looping/incomplete data, manual choices, and path speed scaling. The locomotion and movement suites passed 11 tests. Native React TypeScript project check passed. The baseline new tests failed before implementation.

City Car's drive-by moves from −12 m to +12 m over 4.8 s: the derived speed is 5 m/s, a mean including its initial pause and acceleration. City Bus depart averages 16/11 m/s including its stopped portion. A constant-speed route matches neither nonuniform clip's instantaneous wheel motion nor repeated non-looping animation at every instant. That requires an authored trajectory/phase model and is not claimed here.

`repo test-file` exited 75 without running because its executable reads capacity ledger format 10 while active rows use 11; this reconfirmed blocker g1-m03-472. The local Vitest run above is the authorized fallback.
