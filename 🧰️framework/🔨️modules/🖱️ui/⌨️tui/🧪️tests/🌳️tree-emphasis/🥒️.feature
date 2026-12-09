@capability-tui-tree-emphasis
@oracle-tui-emphasis-pillow
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: Tree Hover Ancestor Emphasis
  Tree labels, chevrons and indentation guides use the semantic emphasized border color.
  Selection retains its foreground and background independently of pointer hover.
  The shared appearance fixture `shared://🌳️tree-emphasis/🔣️.json` lists the items, the expanded folders and the
  cases, and `shared://🌳️tree-emphasis/🧵️vectors/🔣️.json` pins the pointer, rebuild and clip observations.

  THE REFERENCE is Pillow. The oracle reconstructs the parent path of the hovered item from the fixture's items on its
  own, decides the role of every label, chevron and guide, rasterizes the foreground and the background plane of the tree
  with `PIL.ImageDraw` in the palette colours the Rust subject handed over as raw bytes and reads the pixels back, so the
  painted cells are judged against an independent raster and not against the painter's own rules.

  @id-paint-tree-path
  @level-fundamental
  @mode-differential
  Scenario Outline: Paint a tree path from the shared appearance fixture
    Given the items and expanded folders in the tree-emphasis fixture
    And the selected item and filter in case "<case>"
    When the pointer hovers the case item
    Then only the hovered item and its ancestor labels and chevrons are emphasized
    And guides belonging to ancestor branches are emphasized
    And unrelated branch guides retain their normal border color
    And selected labels and backgrounds retain their selection colors
    And the color planes match independent Pillow rendering
    Examples:
      | id                         | case                       |
      | leaf-path                  | leaf-path                  |
      | selected-ancestor          | selected-ancestor          |
      | filtered-path              | filtered-path              |
      | filtered-selected-ancestor | filtered-selected-ancestor |
      | collapsed-folder           | collapsed-folder           |
      | expanded-folder            | expanded-folder            |
      | cleared-path               | cleared-path               |

  @id-expanded-folder-hover
  @level-fundamental
  @mode-differential
  Scenario: Hover an expanded folder without emphasizing its descendants
    Given the expanded-folder fixture case with Folder open beneath Root
    When the pointer hovers Folder
    Then Root and Folder labels and chevrons are emphasized
    And Root branch guides remain emphasized throughout its descendants
    And Folder branch guides beneath Folder retain their normal border color
    And descendant labels retain their normal foreground
    And selection retains its foreground and background

  @id-bold-when-colors-equal
  @level-fundamental
  @mode-differential
  Scenario: Keep hover emphasis visible when semantic palette colors are equal
    Given normal foreground and emphasized border roles resolve to the same terminal color
    When the pointer hovers a leaf
    Then nonselected path labels and chevrons carry the ANSI bold attribute
    And unrelated labels and chevrons retain their original attributes
    And selected path labels and chevrons retain their focused or unfocused selection attributes

  @id-rebuild-hover
  @level-quick
  @mode-conformance
  Scenario: Rebuild a hovered tree
    Given a hovered descendant in an expanded tree
    When its ancestor collapses or the filter changes
    Then stale row positions do not emphasize a sibling
    And the pointer clears over the filter, empty space and the scrollbar and moves between branches

  @id-clip-nested-tree
  @level-quick
  @mode-conformance
  Scenario: Clip a deeply nested tree
    Given a hovered leaf with ancestors above the viewport
    When the viewport clips labels or guides
    Then the visible path guides remain emphasized
    And no paint escapes the tree rectangle
    And keyboard parent and child navigation retains its selection behavior
