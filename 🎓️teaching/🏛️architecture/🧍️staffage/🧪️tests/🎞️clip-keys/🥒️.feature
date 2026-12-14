@capability-staffage-clip-keys
@oracle-numpy-staffage-clip-keys
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: A clip keeps only the keys its tracks need
  A clip is sampled at its fps, but the model keeps a key of a track only where linear interpolation (spherical for a rotation, held for a step track) of its neighbouring keys would miss
  the export tolerance of the sampled value: 1e-9 for translation and scale, 1e-9 rad for a rotation, 1e-6 for a colour. The reduction streams, so no frame is kept. The time table of the clip holds every key time once and every track
  holds the indices of its keys, so the model JSON, the FBX and the GLB carry exactly the same keys. A rotation is a rotation whichever sign its quaternion has, a turn between two keys that
  are more than one frame apart never exceeds 15 degrees, and a drift that stays below the tolerance in one frame but adds up above it over the clip is kept.

  THE REFERENCE is numpy (`np.interp` for vectors and colours, a numpy slerp and a numpy step lookup for the golden keys of the fixture, python-jsonschema judging the animation against the schema), fed with the raw samples and the document the subject hands over as raw
  bytes. The subject reduces and evaluates with the owned kernel. three and assimp reading the same keys are the case `🎞️clip-key-readers`.

  @id-signals-numpy
  @level-quick
  @mode-differential
  Scenario: A signal is reproduced at every frame from its reduced keys
    Given step-like, linear, slowly drifting, kinked, noisy and rotating signals with their reduced keys
    When the keys are evaluated at every original frame time
    Then every frame is within the tolerance of its kind, the first and the last frame are keys and no turn between distant keys exceeds 15 degrees
    And the reduction gives exactly the keys the vectors state

  @id-clip-json-numpy
  @level-quick
  @mode-differential
  Scenario: A reduced clip of the sample figure is reproduced at every frame and is valid
    Given the walk, idle-breathing and bag-swing clips of the sample figure at 30 fps with every original frame of every node track
    When the model animation is rebuilt and its tracks are evaluated at every original frame time
    Then the animation is the one of the vectors, it is valid against the schema and every frame is within the tolerance

  @id-raw-samples
  @level-quick
  @mode-differential
  Scenario: Every raw bone, glyph and colour sample of a real clip is reproduced by its tracks
    Given the moving-point-load clip of the cantilever balcony in the force view (bones, glyphs, colours) and the push-walk clip of the courier in the thermal view
    When the clip is played a second time and every raw sample is compared with the document's tracks at its frame time
    Then the translation, scale, rotation and colour of every sample are within the tolerance, as numpy evaluating the exported tracks says as well

  @id-key-bounds
  @level-quick
  @mode-differential
  Scenario: The tolerances and the largest turn are the documented ones
    Given the kernel constants of the key reduction, a spinning rotation signal and the rebuilt clips of the sample figure
    When the largest turn between distant keys, the largest error and the order of the time table are measured from the keys themselves
    Then the tolerance of vectors, rotations and colours and the 15 degree turn are those of the vectors and no turn or error exceeds them
    And every clip has one strictly increasing time table and strictly increasing key indices on every track
