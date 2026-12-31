Feature: Rewriting static release
  Scenario: Edit and apply the example in a fresh browser
    Given a single-editor rewriting release and an empty browser profile
    When the editor starts
    Then the example has 2 matches and finishes after 1 step
    When I apply the preview to the working graph
    Then the new preview finishes after 0 steps
    When I add a rule node with the keyboard and reload
    Then the rule node and applied graph remain

  Scenario: Explain the site without JavaScript
    Given JavaScript is disabled
    When I open the single-editor release
    Then the editor name and JavaScript requirement appear in English and German

  Scenario: Open the compact menu in a German mobile browser
    Given a German browser with a 390 by 844 pixel viewport
    When the editor starts
    Then the rule editor is displayed in German without horizontal overflow
    When I use the browser keyboard navigation to focus the compact menu and press Enter
    Then the compact menu opens
    When I press Escape
    Then the compact menu closes and its trigger receives focus
    When I open the result tab
    Then the preview reports one completed step in German

  Scenario: Scrub the preview to the original graph
    Given the example has finished a one-step preview
    Then the edited node is marked as changed only in the result graph
    When I move to the previous step
    Then the result graph shows the original node without the change mark or property change, and applying it is disabled
    When I move to the next step
    Then the change mark and new property value return, and applying the result is enabled

  Scenario: Navigate the working graph matches with the keyboard
    Given the example has 2 matches
    When I activate Next match twice with the keyboard
    Then each selection focuses the corresponding nodes in the working graph
    When I activate Previous match
    Then the first match's focused nodes return
    When I activate Show all matches
    Then all matched nodes are marked without a focused match
    And the result preview finishes after 1 step

  Scenario: Recover from a failed required stylesheet
    Given a required stylesheet responds with HTTP 500
    When the editor starts
    Then a visible startup failure and Reload action are shown
    When the stylesheet is available and I choose Reload
    Then the editor starts

  Scenario: Cancel and retry a stalled packed download
    Given the packed core download is stalled on a fresh browser
    When I cancel the download from the startup notice
    Then the notice confirms cancellation and offers Try again
    When the download is available and I choose Try again
    Then the editor opens and the example preview finishes

  Scenario: Export and restore the working graph
    Given the example has 2 matches and a one-step preview
    When I export the graph as complete JSON and apply the preview
    Then the preview finishes after 0 steps
    When I import the exported graph
    Then 2 matches and a one-step preview return and survive reload

  Scenario: Import an archive after editing its original
    Given the example document is exported as an archive
    And the original document gains a rule node
    When I import the exported archive
    Then the imported document has the original rule without the added node
    And the original and copy are listed with distinct document identities
    And reopening the original shows its added rule node
    And reopening the copy shows the archived rule without that node
    And the copy remains saved without a recovery error after reload

  Scenario: Undo and redo an applied graph rewrite
    Given the example has 2 matches and a one-step preview
    When I apply the preview
    Then the next preview finishes after 0 steps
    When I undo the edit
    Then 2 matches and the one-step preview return
    When I redo the edit
    Then the preview finishes after 0 steps

  Scenario: Explain the browser requirement when JavaScript Promise Integration is unavailable
    Given the browser can run JavaScript but lacks WebAssembly JavaScript Promise Integration
    When I open the site in English or German
    Then an alert in that language lists supported browsers including Firefox and Safari
    And the editor does not start

  Scenario: Edit a cyclic graph on the Puzzle board surfaces
    Given the rewriting editor is open with all four graph panes
    Then the find, replace, before and after panes use the Puzzle 2D board renderer
    When I create a cycle in the editable working graph
    Then every edge of the cycle is visible in the working graph
    And the cycle remains editable and survives reload
    And the exported graph contains exactly the three directed port-to-port edges of the cycle

  Scenario: Drop a catalogue kind onto an editable board
    Given the working graph and rule boards are open
    When I drag a node kind to the working graph
    Then a node appears at the drop point only on the working graph
    And undo and redo remove and restore that node
    When I drag the kind to the rule board
    Then a rule node appears at the drop point without changing the working graph
    And undo removes the rule node while the working node survives reload
