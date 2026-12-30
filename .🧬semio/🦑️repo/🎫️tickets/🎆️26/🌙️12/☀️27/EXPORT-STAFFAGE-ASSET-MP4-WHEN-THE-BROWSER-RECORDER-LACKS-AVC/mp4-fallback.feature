Feature: MP4 export works when the browser can draw frames but cannot record AVC

  Scenario: Asset detail can use the built-in encoder without a native MP4 recorder
    Given a browser can rasterize and decode the asset's PNG frames
    And MediaRecorder offers WebM but does not support MP4
    When the reader exports the animated asset as MP4
    Then Staffage writes a playable MP4 using the requested frame rate and duration
    And reports the first-party encoder and absence of alpha

  Scenario: An oversized first-party MP4 job is rejected before raster work starts
    Given the browser needs the first-party MP4 encoder
    When the frame size and count would exceed the encoder's memory budget
    Then Staffage explains how to reduce the job without allocating all its frames
