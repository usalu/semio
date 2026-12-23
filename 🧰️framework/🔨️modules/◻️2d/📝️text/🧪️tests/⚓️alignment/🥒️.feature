@capability-drawing-text-alignment
@oracle-chromium-native-canvas
@comparison-ordered-json-v1
Feature: Drawing Text Alignment
  Text anchors, baselines and authored catalog families in a drawing scene preserve the native canvas placement. The
  reference is the native 2D canvas of Chromium, driven through Playwright; both sides load the authored catalog font
  and project a digest of the painted pixels.

  @id-placement
  @level-quick
  @mode-differential
  Scenario Outline: Canvas Placement Matches a Direct Native Canvas Reference
    Given the committed text vector <vector> of shared://⚓️alignment/🔣️.json with anchor <anchor> and baseline <baseline>
    When the scene is painted onto a canvas
    Then the pixels equal the native canvas text reference
    Examples:
      | id | vector | anchor | baseline |
      | start-alphabetic | 0 | start | alphabetic |
      | middle-middle | 1 | middle | middle |
      | end-top | 2 | end | top |
      | middle-bottom | 3 | middle | bottom |

  @id-authored-fonts
  @level-quick
  @mode-differential
  Scenario Outline: Authored Font Families Preserve Native Canvas Pixels
    Given the committed text vector <vector> of shared://⚓️alignment/🔣️.json with the family <family>
    When the kernel-shaped scene is painted onto a canvas
    Then the pixels equal the native canvas text reference
    Examples:
      | id | vector | family |
      | anta | 4 | Anta |
      | kelly-slab | 5 | Kelly Slab |
      | anta-lines | 6 | Anta |
      | share-tech-mono | 7 | Share Tech Mono |
