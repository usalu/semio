@capability-tui-chrome-emphasis
@oracle-tui-emphasis-pillow
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Window tab outlines and pointer ancestor emphasis
  A window's tab chips draw one continuous outline in a role colour: the hovered chip is emphasized, the active chip
  carries the active colour and every other chip the normal border. The shared appearance fixture
  `shared://🖼️chrome-emphasis/🔣️.json` lists the tabs, the active and hovered chip and the role each chip must draw.

  THE REFERENCE is Pillow. The oracle reads the chip geometry and the theme palette the Rust subject drew from the raw
  bytes of the subject run, rasterizes the outline of every chip with `PIL.ImageDraw` in the colour its role names and
  reads the pixels back, so the ink the terminal paints is judged against an independent raster and not against the
  painter's own rules. The pointer lineage vectors of `shared://🖼️chrome-emphasis/🧵️lineage/🔣️.json` are
  specification vectors that the oracle role answers.

  @id-active-chip-outline
  @level-fundamental
  @mode-differential
  Scenario Outline: Active chips keep a continuous accent outline
    Given three chips in the <corner> corner of a focused or unfocused window
    When the first, middle or last tab is active and the pointer hovers a tab
    Then the hovered chip walls and outline segment use the emphasized border color
    And inactive chip walls use normal borders or emphasized borders on direct hover
    And active chip interiors use the chip surface and ordinary foreground
    And inactive chip interiors use the chip surface with muted text and the existing hover fill
    And every chip wall meets the window outline in one junction, a stated chip in its own state color
    Examples:
      | id           | corner       |
      | top-left     | top-left     |
      | top-right    | top-right    |
      | bottom-left  | bottom-left  |
      | bottom-right | bottom-right |

  @id-ancestor-lineage
  @level-quick
  @mode-conformance
  Scenario: Hovering descendants emphasizes every enclosing chrome frame
    Given a widget nested in a window and widgets nested in navbar and footer
    When the pointer moves among descendants, siblings, empty bodies and overlays, as `shared://🖼️chrome-emphasis/🧵️lineage/🔣️.json` lists
    Then only the hovered lineage has emphasized chrome borders
    And widget hover identity remains the nearest interactive node
    And focus loss, removal and reparenting clear stale emphasized borders

  @id-compact-hover-walls
  @level-fundamental
  @mode-conformance
  Scenario: Compact hover owns shared borders
    Given three compact tabs with each tab active in turn
    When the pointer hovers none or each tab in turn
    Then both walls of the hovered tab use the emphasized border color
    And the unshared active-tab wall retains the active base color
    And a wall shared by hovered and active tabs uses the emphasized border color

  @id-shared-wall
  @level-fundamental
  @mode-conformance
  Scenario: Abutting chips share a wall and retain connected outlines
    Given adjacent chips in any corner
    When one tab is active and the pointer hovers its neighbor
    Then the chips use one shared wall with a connected junction
    And the hovered chip has priority on that wall
