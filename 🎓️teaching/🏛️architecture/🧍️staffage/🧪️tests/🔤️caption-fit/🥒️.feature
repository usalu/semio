@capability-staffage-caption-fit
@oracle-pymupdf-staffage-text-width
@comparison-ordered-json-v1
Feature: Captions and scale-bar labels fit their drawing and their sheet cell
  Text is measured with the Helvetica advance widths the renderer uses (Adobe core font metrics, Arial as metric twin) and with the advances of the Anta files of the repo, so the scene reserves exactly the room its titles, subtitles and scale-bar labels need,
  and the caption above each cell of a views sheet wraps to the width of that cell.

  THE REFERENCE is PyMuPDF (🐍️.py): its built-in Helvetica and Helvetica-Bold and the Anta font files give the width of every string. The texts that the scenes, the explanation boxes and the sheet captions
  produce are stored in `🧫️fixtures/🔣️.json`; the subject proves the owned code still produces them and checks their fit with its own widths, the oracle checks their fit with PyMuPDF.

  @id-helvetica-widths
  @level-quick
  @mode-differential
  Scenario: The width table agrees with PyMuPDF
    Given every printable ASCII character and German strings with umlauts, regular and bold
    When their widths are measured
    Then the table and PyMuPDF agree within 0.1 %

  @id-anta-widths
  @level-quick
  @mode-differential
  Scenario: The Anta widths agree with PyMuPDF measuring the Anta files
    Given ASCII, Latin-1, symbols and strings with umlauts, regular and bold
    When their widths are measured in Anta
    Then the table and PyMuPDF agree within 0.1 %

  @id-anta-face
  @level-quick
  @mode-differential
  Scenario: The measured face is the face the SVG writer names first
    Given the gas hob at 1:100 in plan written as SVG
    When the font families of its texts are read and Anta is compared with Helvetica
    Then the only first family is Anta and Anta is wider than Helvetica

  @id-scene-text
  @level-quick
  @mode-differential
  Scenario: Every text of a scene stays inside the scene
    Given the gas boiler and the gas hob at 1:200, the gas hob at 1:100 and the ceiling diffuser at 1:50 in all viewpoints and both languages
    When the extent of every text is measured
    Then no text starts left of the scene or ends right of it

  @id-explanation-boxes
  @level-quick
  @mode-differential
  Scenario: Explanation boxes wrap every line inside the frame
    Given the explanation of an unavailable scale in both languages at 50, 60 and 80 mm
    When the width of every line is measured in the face it is written in
    Then no line with a space is wider than the frame less its margins

  @id-sheet-captions
  @level-quick
  @mode-differential
  Scenario: Sheet captions wrap to their cell
    Given a long caption and narrow cells
    When it is wrapped
    Then no line is wider than the cell unless it is a single word and the lines join to the caption

  @id-query-titles
  @level-quick
  @mode-differential
  Scenario: The footer of a drawing names its pose, clip or transition by title in the reader's language
    Given the decentralised HRV fan drawn as a pose, as a clip at half a second and as a transition from off to supply a quarter second in
    When the footer line of the drawing is read in English and in German
    Then it ends with the title of the pose, the title of the clip with its time, or the titles of both poses with the time, as the asset document states them, never with an identifier
