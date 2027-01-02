Feature: The asset detail sections state scale, time, assumptions, provenance and export honestly
  Scenario: Only the opened asset runs its editor
    Given the reference walker detail is closed behind the glass
    Then its drawing preview is present
    And its viewer controls are absent
    When the walker detail opens
    Then stepping the transport advances the timeline
    When the walker detail closes
    Then its clock is disposed and its drawing preview returns

  Scenario: A catalog only loads the viewer when the reader intends to open an asset
    Given the asset category has opened on a phone
    Then the viewer runtime has not been requested
    When the reader hovers an asset with speculative downloads enabled
    Then the viewer runtime starts loading and the asset stays closed
    When the reader uses Data Saver and hovers an asset
    Then the viewer runtime loads only after the reader opens the asset

  Scenario: Size on paper at every preset scale
    Given the reference walker, 1.73 m high
    When the dimensions section is shown
    Then its paper table reads 3.46, 8.65, 17.3 and 34.6 mm for 1:500, 1:200, 1:100 and 1:50
    And in German the decimal separator is a comma
  Scenario: The timeline can be driven by marker and keyboard
    Given the walk clip of the reference walker at time 0
    When the second event marker is activated
    Then the timeline seeks to 0.05 seconds
    When the right arrow key is pressed on the timeline
    Then it seeks one frame, 1/30 second, ahead
  Scenario: Poses and clips are one radio group each
    Given no selection
    Then the default clip is checked
    When the arrow key is pressed on a clip card
    Then the next clip is selected
  Scenario: Export states are honest
    Given capabilities with DWG missing and WebM unsupported
    Then DWG is unavailable with its reason, WebM is unsupported with its reason, SVG is available
    And a running export shows progress and can be cancelled with the detailed formats folded
  Scenario: Detailed exports fold without losing settings
    Given a drawing with a quick export and detailed formats
    When the reader changes the PDF sheet and folds the detailed formats
    Then the quick export remains available
    When the drawing changes and the reader opens the formats again
    Then the PDF sheet still reflects the reader's selection
  Scenario: Sources are never colour only
    Then every source tag has its own words in English and German and a citation tooltip
  Scenario: Provenance counts citations
    Then the walker's references are cited 11, 4, 2 and 1 times
