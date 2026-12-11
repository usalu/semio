@capability-staffage-frame-timing
@oracle-pyav-staffage-frame-timing
@comparison-ordered-json-v1
Feature: Deterministic frame timing and honest video encodings
  A clip is sampled at t = n / fps and encoded at that exact constant frame rate. The nearest number of intervals gives the frame count of a looping clip, one more frame a non-looping clip.

  THE REFERENCE is PyAV (the facts of ffprobe, with the ffmpeg of its wheel): the oracle schedules the frames itself, encodes and decodes clips of the same shape (H.264 yuv420p MP4 and VP9 WebM with alpha) and states what PyAV reports; the subject exports the walk cycle with the owned writer and reads it back with PyAV through the locked tool port.

  @id-frame-schedule
  @level-quick
  @mode-differential
  Scenario: A clip is sampled at t = n / fps
    Given a looping clip of 1.2 s and a non-looping clip of 1.2 s at 25 fps
    Then the looping clip has 30 frames, the non-looping clip 31, and frame n sits at exactly n / 25 s
    And a clip of 0.1 s at 15 fps has 2 frames and a rate or duration of zero is refused

  @id-mp4-export
  @level-quick
  @mode-differential
  Scenario: MP4 from the CLI is duration-aligned, constant rate, yuv420p
    Given the walk cycle of the walking commuter
    When it is exported as MP4 at 12 fps
    Then the probe reports H.264, yuv420p, 14 frames at 14 / 1.2 frames per second, a duration within one frame and equal packet spacing

  @id-webm-export
  @level-quick
  @mode-differential
  Scenario: WebM from the CLI is VP9 with alpha
    Given the walk cycle of the walking commuter
    When it is exported as WebM at 12 fps
    Then the probe reports VP9, the alpha_mode tag, 14 frames, equal packet spacing and a decode with libvpx-vp9 that holds transparent and opaque pixels

  @id-first-party-mp4
  @level-quick
  @mode-differential
  Scenario: The first-party browser MP4 decodes with the exact frame count and rate
    Given five frames of 32 by 32 pixels at 10 fps
    When they are encoded by the first-party H.264 I_PCM writer
    Then ffmpeg decodes 5 frames at 10/1 frames per second without alpha

  @id-missing-ffmpeg
  @level-quick
  @mode-differential
  Scenario: A missing encoder is named
    Given a tool port whose registry cannot provide ffmpeg
    When the walk cycle is exported as MP4
    Then the export fails with the error that names ffmpeg with a bilingual reason

  @id-missing-rsvg
  @level-quick
  @mode-differential
  Scenario: A missing rasteriser is named
    Given a tool port whose registry cannot provide rsvg-convert
    When the walk cycle is exported as MP4
    Then the export fails with the error that names rsvg-convert and librsvg in German

  @id-tool-port
  @level-quick
  @mode-differential
  Scenario: A program that is not on the PATH is the same named error and a running one can be cancelled
    Given a program name that does not exist and a program that sleeps for a minute
    When the first is run and the second is aborted after 200 ms
    Then the first fails as a missing tool and the second as an abort

  @id-video-capabilities
  @level-quick
  @mode-differential
  Scenario: Capabilities are probed honestly
    Given the video capabilities of this host
    When the codecs are listed
    Then the first-party MP4 writer is always available, MediaRecorder codecs only when the host has them and WebM alpha is unverified
