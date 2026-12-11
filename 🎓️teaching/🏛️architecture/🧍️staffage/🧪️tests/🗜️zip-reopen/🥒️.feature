@capability-staffage-zip-reopen
@oracle-python-zipfile-staffage-zip-reopen
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: PNG sequence ZIP reopens in independent readers
  The PNG sequence of a clip is written as a stored ZIP with a manifest. THE REFERENCE is python's zipfile: it lists, CRC-checks and reads back the archive the subject exported; the manifest is judged by python-jsonschema. The subject reads the same archive with its own central directory parser and CRC-32.

  @id-walk-cycle-zip
  @level-quick
  @mode-differential
  Scenario: The walk cycle exported as PNG sequence is a valid ZIP with a manifest
    Given the walk cycle of the walking commuter at 1:100 and 12 fps
    When it is exported as png-sequence
    Then python zipfile finds no bad member (every CRC-32 verifies)
    And the archive lists manifest.json and frame-000000.png to frame-000013.png in order
    And every frame starts with the PNG signature
    And the manifest states the effective rate 14 / 1.2 s (12 fps asked, the 1.2 s loop holds 14 frames), 14 frames, exact frame times n / that rate, the asset, the view and the scale 1:100

  @id-schedule-and-cancellation
  @level-quick
  @mode-differential
  Scenario: A frame source that disagrees with the schedule is refused and cancellation is honoured
    Given a schedule of three frames and a source that yields one frame, and an aborted signal
    When the PNG sequence ZIP is written
    Then the short source is refused with the schedule needing 3 frames, the aborted write rejects and an empty file is not a ZIP
