@capability-staffage-label-fit
@oracle-playwright-staffage-label-fit
@comparison-ordered-json-v1
Feature: Labels fit their controls on the page of an asset
  The page of an asset is measured as bounding boxes in Chromium, in both languages, at a phone width, at both tablet widths and at a desktop width, on the built site or on a running one.

  THE REFERENCE is the text metrics of the browser: Chromium, driven by Playwright, measures the advance width of every single-line label in the computed font of its control with the canvas, a path that shares no code with the boxes of the laid-out text the owned measurement reads, and no label may be wider than the room of its control by either. The other bounds (no overlap, no control outside the window, touch targets of 44 px, texts of the drawing inside the drawing) are the authored specification of the scenario.

  @id-controls
  @level-long
  @mode-differential
  Scenario Outline: Controls at <width> px in <language>
    Given the built site in a browser window <width> px wide that chose <language>
    When the page of the walking commuter is open with its clip held at 0.5 s
    Then no label of a button, segment, link or summary reaches outside its control
    And no segment of a choice lies over another segment or outside its choice
    And no control reaches outside the window and the page does not scroll sideways
    And on a touch screen every button, segment, summary and select is at least 44 px high
    And every text of the drawing, its caption with the held time included, lies inside the drawing

    Examples:
      | id       | width | language |
      | w320-en  | 320   | English  |
      | w320-de  | 320   | Deutsch  |
      | w768-en  | 768   | English  |
      | w768-de  | 768   | Deutsch  |
      | w1024-en | 1024  | English  |
      | w1024-de | 1024  | Deutsch  |
      | w1440-en | 1440  | English  |
      | w1440-de | 1440  | Deutsch  |
