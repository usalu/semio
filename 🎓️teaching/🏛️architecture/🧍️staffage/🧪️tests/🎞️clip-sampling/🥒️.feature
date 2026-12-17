@capability-staffage-clip-sampling
@oracle-three-d3-staffage-clip-sampling
@comparison-ordered-json-v1
Feature: Clips are sampled deterministically at any time
  A clip key shows a pose at its time; between two keys every bone offset and the thermal binding blend by the eased weight of the earlier key
  (linear, smooth = 3t² − 2t³, in = t², out = 1 − (1 − t)², step = 0 until 1), angles linearly in degrees. Scalar tracks interpolate with their own ease
  and hold their end values. A looping clip wraps its time modulo the duration, any other clip clamps to [0, duration]. Frame n sits at t = n / fps:
  frame = floor(t · fps + 1e-9). Contacts follow the clip's half-open spans; a phase is the first one containing the time.

  THE REFERENCE for the ease curves is three.js `MathUtils.smoothstep` and d3-ease `easeQuadIn/easeQuadOut/easeLinear`, answered by the oracle handler of the adapter; the key samples
  are the hand-computed numbers of the fixture, which the oracle states; the passenger blend is d3-interpolate `interpolateNumber` under the three.js smoothstep weight.

  @id-ease-curves
  @level-quick
  @mode-differential
  Scenario: The ease curves have the hand-computed values
    Given the ease samples of the fixture
    When the owned ease is evaluated at each
    Then it equals the library curve of three.js and d3-ease at every sample

  @id-ease-grid
  @level-quick
  @mode-differential
  Scenario: The eases agree with three.js and d3-ease on a dense grid
    Given the grid 0, 0.01 up to 1
    When smooth, in, out and linear are evaluated
    Then they equal three.js smoothstep, d3 easeQuadIn, easeQuadOut and easeLinear

  @id-wrap-times
  @level-quick
  @mode-differential
  Scenario: A looping time wraps and any other time clamps
    Given the wrap samples of the fixture
    When the clip time is computed
    Then looping times lie in [0, duration) and other times in [0, duration]

  @id-cycle-boundaries
  @level-quick
  @mode-differential
  Scenario: Cycle boundaries are representable and swallow no adjacent instant
    Given the durations and cycle numbers of the fixture
    When the cycle and the wrapped time of the boundary and of the instants 1e-8 around it are computed
    Then the boundary starts its cycle at time zero and the instant before it belongs to the previous cycle

  @id-frame-numbers
  @level-quick
  @mode-differential
  Scenario: Frames are numbered by floor(t · fps + 1e-9)
    Given the frame samples of the fixture and the idle-breathing clip at 7 / 30 s
    When the frame is computed
    Then it is the number of the fixture

  @id-key-offsets
  @level-quick
  @mode-differential
  Scenario: Bone offsets interpolate between keys by the eased weight
    Given the key samples of the fixture
    When the clips are sampled
    Then the bone offsets and the load scales are the hand-computed numbers

  @id-scalar-tracks
  @level-quick
  @mode-differential
  Scenario: Scalar tracks bind to the thermal inputs and the loads
    Given the track samples of the fixture
    When the clips are sampled
    Then the emitter and the load scale are the hand-computed numbers

  @id-transition-clamp
  @level-quick
  @mode-differential
  Scenario: A transition blends and clamps outside its duration
    Given a transition from stand to carry-bag over 1 s
    When it is sampled at 0.5 s, before 0 and after 1 s
    Then the middle is the hand-computed blend and it shows the first and the last pose outside

  @id-passenger-blend
  @level-quick
  @mode-differential
  Scenario: Passenger bindings blend like the carrier
    Given a passenger whose activity is 1 met at stand and 3 met at carry-bag with breathing rest and run
    When the transition is sampled across its duration
    Then the activity blends linearly by the eased weight and the breathing steps at the half

  @id-phases-contacts
  @level-quick
  @mode-differential
  Scenario: Phases and contacts follow the half-open spans
    Given the phase and contact samples of the fixture
    When the phase and the contacts are looked up
    Then they are the first phase containing the time and the anchors of the spans

  @id-deterministic-periodic
  @level-quick
  @mode-differential
  Scenario: Sampling is deterministic and periodic
    Given every clip of the sampling asset at several times
    When it is evaluated twice and three durations later
    Then bones and kinematics are identical, and frame and phase repeat while the bones advance by the planted distance

  @id-load-never-reverses
  @level-quick
  @mode-differential
  Scenario: A rising load never reverses
    Given a smooth load track with the keys 0, 0, 1, 1 at 0, 1, 2, 3 s
    When the clip is sampled every 0.1 s
    Then the load scale is never below 0 although the spline undershoots
