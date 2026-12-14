@capability-staffage-cast-export
@oracle-ajv-jsdom-staffage-cast-export
@comparison-ordered-json-v1
Feature: A cast manifest becomes figure-only frames
  A cast manifest names renderings of the staffage archive. Each cast is written to one folder with an index and one SVG per distinct frame. All frames of a cast share one
  viewBox and one world origin, so playing them back never jumps. The vectors live in `🧫️fixtures/🎭️cast-export/🔣️.json`.

  THE REFERENCES are ajv (draft-07 validation of the manifest schema) and jsdom (the exported SVG read back with a W3C XML parser). The subject reads the output with string scans and the dependency-free twin; the oracle with jsdom and ajv. Process scenarios are observed by both through the command line.

  @id-manifest-schema
  @level-quick
  @mode-differential
  Scenario: The manifest schema is enforced by two implementations
    Given the fixture manifest, the course manifest and the invalid casts of the fixture
    When each is validated by ajv and by the dependency-free twin
    Then both accept the valid manifests and both reject every invalid cast, including unknown viewpoints, scales, frame rates, flow layers (the layers and options of the retired transport overlay among them), flow options without their layers and timelines

  @id-frames-and-index
  @level-quick
  @mode-differential
  Scenario: A clip yields durationS times fps frames and a pose one frame
    Given a looping walk cycle at 15 fps and a plain radiator pose
    When the casts are exported
    Then the clip has 18 frames and the pose one frame at fps 1

  @id-thinning
  @level-quick
  @mode-differential
  Scenario: A long schedule is thinned to 600 samples
    Given a toaster clip and a 100 s radiator timeline at 15 fps
    When the casts are exported
    Then each has 600 frames with a fractional fps, the timeline ends exactly on its last key time and identical frames are written once

  @id-mirror
  @level-quick
  @mode-differential
  Scenario: The cast is mirrored about the world origin
    Given the same cast with and without mirror in elevation, plan and front
    When the casts are exported
    Then the bounds are reflected, the mirrored frames carry a matrix with a negative x scale and the plain frames do not

  @id-viewpoints
  @level-quick
  @mode-differential
  Scenario: The viewpoints draw different pictures
    Given a tilt window in elevation and in front and a walking commuter in plan
    When the casts are exported
    Then the pictures differ, the plan is shallow and the plan limbs stretch from frame to frame

  @id-timeline-sorted
  @level-quick
  @mode-differential
  Scenario: A timeline is sorted by time
    Given a timeline whose keys are listed out of order
    When the cast is exported
    Then the frames equal those of the sorted timeline

  @id-theme-ink
  @level-quick
  @mode-differential
  Scenario: The theme chooses the ink of the analytic views
    Given a thermal radiator cast in the dark and in the light theme
    When the casts are exported
    Then the dark cast draws the dark-theme ink only and the light cast the light-theme ink only

  @id-flow-view
  @level-quick
  @mode-differential
  Scenario: The air of a cast is drawn by the flow view
    Given a breathing figure with the flow layers streams, moisture and pathlines after 3 s of developed air, and the same figure without flow
    When the casts are exported
    Then every frame of the first holds stream lines, vapour clouds and parcel paths and no mark of a layer it did not ask for, no emitter marker and no text
    And the provenance names the flow layers, the figure bounds, parts and height equal those of the cast without flow, and maxPaths counts the paths of its fullest frame

  @id-air-developed
  @level-quick
  @mode-differential
  Scenario: The air is developed before the first frame
    Given looping casts of a breathing figure with pathlines after 0.001 s and after 5 s of developed air, and a pose with streams and pathlines after 5 s
    When the casts are exported
    Then the first has no path in frame 0, the others have, the pose in its single frame
    And flowStrokeMm widens the paths in proportion, flowSpacingMm thins them, flowTrailS fades them in four steps of opacity
    And a cast with flow layers and no flowDevelopS is refused

  @id-cancellation
  @level-quick
  @mode-differential
  Scenario: A cancelled export stops between frames and leaves the output untouched
    Given the cancellation fixture with one quick cast and three slow thermal casts of 600 frames each, the quick cast already exported
    When the abort signal fires after 30 frames of the first slow cast, or the command line receives SIGTERM during the first slow cast
    Then exactly 30 frames were rendered, no temporary folder and no partial cast remain, the finished cast is byte for byte unchanged and the command exits with 130 after printing `[cancelled]`

  @id-progress
  @level-quick
  @mode-differential
  Scenario: Progress is reported per process, cast and frame
    Given the quick cast of the cancellation fixture
    When the command line exports it
    Then stderr names the process (`[pid n] ppid m`), the cast (`[cast 1/1] quick`) and the frames (`[1/1] Rendering cast frames / Besetzungsbilder werden gerendert`) and the exit code is 0

  @id-python-tree-kill
  @level-quick
  @mode-differential
  Scenario: The Python render pipeline kills the whole exporter process tree when it is cancelled
    Given the same slow casts started through `ensure_casts` from Python and a KeyboardInterrupt after the first cast starts
    When the interrupt arrives while the exporter runs
    Then the repo shim, the bun process and its parent are gone, the cache folder is byte for byte as before, no temporary folder remains and the progress lines reached the caller

  @id-linked-entry
  @level-quick
  @mode-differential
  Scenario: The command runs when it is started through a symbolic link or junction
    Given the exporter file addressed through a linked folder, as a symlinked checkout or `/var` on macOS does
    When bun runs it with the quick cast
    Then it reports `[cast 1/1] quick`, writes the cast and exits 0 instead of doing nothing silently

  @id-bad-input
  @level-quick
  @mode-differential
  Scenario: Cancellation and bad input leave nothing behind
    Given an aborted signal, an unknown cast id and a `--language` flag
    When the exporter runs
    Then it throws before writing a cast folder

  @id-stable-viewbox-figure-only
  @level-quick
  @mode-differential
  Scenario: Every frame of a cast shares one viewBox and draws the figure only
    Given every cast of the fixture manifest exported
    When the frames of each cast are read back
    Then there is one viewBox whose size matches the bounds, the origin lies inside it, no frame holds text, a legend, an annotation or a background and each holds the cast group

  @id-sound-frames
  @level-quick
  @mode-differential
  Scenario: Frames are deterministic, thermal casts change and no frame holds a NaN
    Given the walker and radiator thermal casts, the plain radiator exported twice and a thermal clip of a kettle with a coupled wall
    When the casts are exported
    Then the first and the last frame of a thermal cast differ, two exports are byte for byte equal and no frame of the kettle contains NaN

  @id-parent-watch
  @level-quick
  @mode-differential
  Scenario: A parent watcher calls back once when the parent vanishes
    Given a watcher on a parent that is alive and then vanishes
    When the watcher is stopped and a second watcher is stopped at once
    Then the callback never ran while the parent lived, ran once after it vanished and never ran after the stop

  @id-hard-killed-parent
  @level-quick
  @mode-differential
  Scenario: A hard-killed parent cancels the exporter
    Given the slow casts started with the process id of a parent that is killed after the first cast starts
    When the parent is killed with SIGKILL
    Then the exporter exits with 130 within thirty seconds after printing `[cancelled]` and leaves an empty output folder
