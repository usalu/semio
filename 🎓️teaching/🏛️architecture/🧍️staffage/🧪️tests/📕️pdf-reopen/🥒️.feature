@capability-staffage-pdf-export
@oracle-pikepdf-staffage-pdf-reopen
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: PDF export reopens in independent readers
  THE REFERENCE is pikepdf (qpdf's engine), PDFium and reportlab's Adobe metrics: the subject writes the PDF and hands over its bytes, the oracle reopens them with its own readers.

  @id-structure-and-boxes
  @level-quick
  @mode-differential
  Scenario: A written PDF passes the structure check and reports its pages
    Given two drawing scenes, one 80 mm by 50 mm and one 100 mm by 30 mm, of a walking commuter at 1:100
    When they are written as one PDF 1.7 and opened with pikepdf
    Then the qpdf structure and stream check reports no problem and the file has two pages
    And the title and the subject name the asset, the scale, the time and the representation in both languages without the raw representation id
    And every MediaBox equals the sheet size times 72 divided by 25.4 points

  @id-raster-size
  @level-quick
  @mode-differential
  Scenario: A 1.80 m figure at 1:100 renders as 18 mm
    Given the drawing scene of a 1.80 m figure at 1:100 on an 80 mm by 50 mm sheet
    When PDFium renders it at 254 dpi
    Then the raster is 800 by 500 pixels within one pixel
    And the figure measures 18 mm by 6 mm plus or minus 0.2 mm in the raster
    And the tiling pattern paints more than one colour and the tinted area has the expected blue

  @id-winansi-text
  @level-quick
  @mode-differential
  Scenario: The text keeps the middle dot, the superscript two and the degree sign
    Given strings with a middle dot, a superscript two, a degree sign, a minus sign and a less-or-equal sign
    When they are encoded for WinAnsi and the text of the PDF is extracted
    Then the glyphs WinAnsi has are kept, those it lacks are transliterated and the labels are readable

  @id-helvetica-widths
  @level-quick
  @mode-differential
  Scenario: The Helvetica advance widths equal the Adobe metrics
    Given four sample strings in regular and bold
    When their advance widths are measured
    Then they equal reportlab's Adobe metrics to six decimals

  @id-deterministic-progress-cancel
  @level-quick
  @mode-differential
  Scenario: The writer is deterministic, reports progress and honours cancellation
    Given the same drawing scene written twice and a two-page document
    When the bytes are compared, the progress is observed and an aborted signal is passed
    Then the bytes are identical, progress reports one and two of two pages and the aborted write throws
