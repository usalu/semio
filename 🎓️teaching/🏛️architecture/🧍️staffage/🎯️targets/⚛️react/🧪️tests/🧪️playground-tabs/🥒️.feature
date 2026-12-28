Feature: Three playgrounds over one scene, each placed figure and the whole timeline playable
  The section, the floor plan and the 3D playground are tabs with addresses of their own over one shared scene; a figure placed in one is in the others at the same position.

  Scenario: The tabs and their addresses
    Given the playground page
    Then it offers Section, Floor plan and 3D at "#/playground", "#/playground/plan" and "#/playground/3d" in the reader's language
    And a figure placed in the section is at the same place in the floor plan and still there after going back

  Scenario: Quick formats leave the detailed export setup intact
    Given the floor plan contains an authored figure and Detailed export has a format selected
    When the reader opens the quick formats menu with the keyboard
    Then PDF is available without changing the detailed format
    And Escape restores focus to the menu button
    When the reader chooses quick PDF
    Then the downloaded file is a PDF of the scene
    And the detailed format stays selected

  Scenario: Every scene style and scale fits a narrow phone
    Given the floor plan at a viewport width of 320 CSS pixels
    When the reader opens Scene settings in English or German
    Then every style and scale option is within the viewport horizontally
    And tapping Retro and Custom selects each option
    And the custom scale denominator is available

  Scenario: Quick formats report format limits
    Given the floor plan is showing a thermal colour field
    When the reader opens the quick formats menu
    Then DXF and DWG explain that they cannot preserve the thermal colours
    And activating those entries does not start a download

  Scenario: Quick DWG reports an unavailable encoder
    Given the floor plan contains an authored figure and the DWG encoder cannot be loaded
    When the reader chooses quick DWG
    Then the reason from the encoder appears in the reader's language
    And no drawing is downloaded

  Scenario: The palette loads previews as they come into view
    Given the floor plan and a palette with entries outside its visible area
    When the palette scrolls to a new entry
    Then the visible entry starts loading its preview
    And pending preview work for entries leaving the visible area is cancelled

  Scenario: The section chooses between the side and the front elevation
    Given the section playground
    Then the viewpoint is one radio group of side elevation and front elevation, and the floor plan and the 3D playground offer none

  Scenario: A figure is dragged in both directions in the floor plan
    Given a placed figure in the floor plan and one metre on screen is some pixels
    When the pointer moves one metre to the right and half a metre up
    Then the figure is one metre further ahead and half a metre to its left, and a polite status says so

  Scenario: A placed figure can be selected by keyboard or click
    Given two placed figures and the second is selected
    When the first figure receives keyboard focus
    Then a focus indicator appears on the first figure and the second stays selected
    When the reader presses Enter
    Then the first figure is selected
    When the reader focuses the second figure and presses Space
    Then the second figure is selected
    When the reader clicks the first figure
    Then the first figure is selected

  Scenario: A cancelled drag preserves the placement
    Given a placed figure in the floor plan
    When the pointer moves the figure and the browser cancels the gesture
    Then the figure returns to its original position without recording a move

  Scenario: Yaw and mirroring are drawn in the floor plan
    Given a placed figure in the floor plan turned by 90 degrees and mirrored
    Then the plan turns it about its ground point, a positive yaw turning the forward direction up the page, to the left, and flips it across its forward axis
    And the page does not say the mirror is ignored

  Scenario: Every figure plays on its own
    Given two placed figures
    When the first is paused, scrubbed, played again, set not to loop, sped up and given another clip
    Then only the first changed

  Scenario: The window of a figure is adjusted on the timeline by keyboard
    Given a placed figure with its bar on the timeline
    When the reader presses Right, Shift+Right, Home on the start handle and Shift+Left, Alt+Right, End on the length handle
    Then the start moves by 0.1 s, 1 s and to 0, the length by 1 s less, 0.01 s more and to the end of the timeline, and each change is announced

  Scenario: One transport for the whole timeline
    Given a placed figure
    Then the timeline has play, step, scrub, rate and loop, and its length follows the longest window until the reader sets it

  Scenario: The page follows the catalog
    Given a figure with a clip the catalog's next revision of its asset no longer has
    When the category is loaded again
    Then the clips offered are those of the new revision and the missing pick is named while its default plays

  Scenario: The 3D playground shows every placed figure in one scene with progress and cancel
    Given two placed figures in the 3D playground
    Then it prepares one scene with a progress bar and a cancel button, shows it, offers the five camera presets and keeps the chosen one
    And cancelling stops the preparation and "Try again" prepares it again
    And an asset without a model at the chosen scale is named and no other scale stands in

  Scenario: Both languages
    Given the German reader
    Then the tabs, the timeline and the controls are named in German

  Scenario: Keep the stage and picker available for composing
    Given a catalog with 65 ready assets and an empty playground
    Then all 65 can be reached in the picker and placed
    And keyboard shortcuts expand on request without leaving the stage

  Scenario: Inspect numerous placement tracks
    Given more timeline tracks than fit in the panel
    When a reader scrolls to the final track
    Then the time ruler remains visible and the transport stays in place

  Scenario: The stage and picker fit the workspace
    Given an opened playground on a desktop
    Then the stage grows with the available height beside the independently scrolling picker
    And scene settings start folded with all three views reachable
    When the same playground opens on a phone
    Then the stage is visible before scrolling
    And the searchable asset picker follows the stage before the timeline

  Scenario: Inspect a large drawing at print size
    Given a drawing wider than the playground stage at print size
    When the reader switches to print size
    Then the stage can receive keyboard focus and has a visible horizontal scrollbar
    And scrolling the drawing emphasizes its panel
    When the reader chooses fit again on a phone
    Then the whole drawing fits inside the stage
    And rotating a placed figure inside the fitted plan leaves the drawing fitted

  Scenario: Choose a representation without covering the toolbar
    Given an English or German playground
    When the representation choices open
    Then the field and choices fit their text within the viewport
    And a reader can choose the final representation with the keyboard

  Scenario: Resume loading assets
    Given a reader stopped the playground catalog load
    When they choose to try again
    Then the remaining ready assets can be placed

  Scenario: Zoom the floor plan
    Given the floor plan playground
    When the reader scrolls up over the drawing
    Then the drawing grows
    When the reader selects zoom out
    Then the drawing shrinks
    And the point beneath the pointer remains fixed
    When the reader drags empty space
    Then the drawing pans
    When the reader spreads two fingers over empty space
    Then the drawing grows

  Scenario: Load only the visible palette page
    Given a catalog with more than one page of assets
    When the playground opens
    Then the palette lists the first page from the manifest
    And each place button includes the visible name and height of its asset
    And only visible or placed assets are loaded
    When the reader turns the page
    Then its assets load without loading the whole catalog

  Scenario Outline: Filter and place houses in every playground
    Given a catalog with humans and houses
    And the <playground> playground is open
    When the reader filters the palette to houses
    Then houses are offered and humans are hidden
    When the reader places a house
    Then the house is added to the shared scene

    Examples:
      | playground |
      | section    |
      | floor plan |
      | 3D         |

  Scenario: Fit an asymmetric building site
    Given a house with a basement and sloping terrain
    When I fit the section and floor plan
    Then the drawing remains inside each stage including the terrain below ground
  Scenario: An artist styles a floor plan
    Given a placed figure has authored alternate styles
    When the artist chooses an alternate style in the scene settings
    Then only the selected rendition is requested
    And the plan and its SVG export contain the authored artwork
