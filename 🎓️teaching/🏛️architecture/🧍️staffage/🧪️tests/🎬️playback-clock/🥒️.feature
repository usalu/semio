@capability-staffage-playback-clock
@oracle-numpy-staffage-playback-clock
@comparison-ordered-json-v1
Feature: A cast shows one frame per instant of scene time
  Live playback, seeking, previews and the exporter share one pure function of cast time: frame = floor(t · fps + 1e-9); a looping cast wraps its
  time at durationS exactly, any other cast holds its last frame. Export schedules distribute the nearest whole number of intervals
  over the actual duration. Loops wrap at the end; one-shot schedules include the final pose.

  THE REFERENCE is numpy: it recomputes the frame with numpy.floor, the loop wrap with numpy.mod, the hold with numpy.clip and the schedule times with numpy.arange and
  numpy.linspace from the vectors of `🧫️fixtures/🎬️playback-clock/🔣️.json`, sharing no code with the owned clock or exporter.

  @id-authored-frames
  @level-quick
  @mode-differential
  Scenario: The authored cast times map to the authored frames
    Given the playback vectors with their sample times, among them a whole loop, a fractional loop period, a hold of the last frame, thinned casts and a static cast
    When each sample time is played
    Then the frame shown is the authored frame of the vector

  @id-export-roundtrip
  @level-quick
  @mode-differential
  Scenario: Export frame n comes back as frame n
    Given the exported, thinned schedule of every schedule vector
    When each frame time n / fps is played back
    Then the frame shown is n, a loop wraps at its duration to frame 0 and a transient holds its last frame beyond its duration

  @id-raw-and-cast-interval
  @level-quick
  @mode-differential
  Scenario: A fractional one-shot duration reaches the last pose
    Given the raw and the cast schedules of the vectors shorter than ten seconds, a non-looping clip of 0.72 s requested at 30 fps among them
    When the schedules are exported
    Then both use the same interval with the same frame count, the times are evenly spaced, a one-shot schedule ends exactly on its duration and a loop shows frame 0 again at its duration

  @id-pure-clock
  @level-quick
  @mode-differential
  Scenario: The clock is a pure function of time
    Given the playback vectors
    When 400 frames are seeked straight to their times and the same times are reached by an accumulating clock
    Then the frames agree
