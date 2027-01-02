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
    And the authored edge label remains visible on the board after reload and is included in the exported graph
    And the unlabelled edge is drawn without an identifier caption

  Scenario: Keep same-kind rule window selections independent
    Given the example rule has at least two nodes
    When I open another find window with the window shortcut
    And I select a different node in each window
    Then each board retains its own selection when focus changes
    When I press Delete in the duplicate window
    Then the shared rule loses only that window's selected node
    And one Undo restores the original nodes in both views
    When I select distinct nodes again, ending in the duplicate, and use the original window's Delete button
    Then the shared rule loses only the node selected in the original window
    And one Undo restores the original nodes in both views

  Scenario: Load a graph that requires scene resource pages
    When I import three nodes and 451 directed connections with enough authored annotation text to require scene resource pages
    Then the working Puzzle board displays all three nodes and all 451 connections
    When I connect the last node's output to the first node's input, save and reload
    Then the board still displays all 452 connections at their authored node positions
    And graph export retains the closing directed connection, every parallel connection and its authored annotation

  Scenario: Drop a catalogue kind onto an editable board
    Given the working graph and rule boards are open
    When I drag a node kind to the working graph
    Then a node appears at the drop point only on the working graph
    And undo and redo remove and restore that node
    When I drag the kind to the rule board
    Then a rule node appears at the drop point without changing the working graph
    And undo removes the rule node while the working node survives reload

  Scenario: Match and apply a cyclic port graph
    Given a directed triangle is imported from GraphML
    When I create a rule from all three selected nodes and mark the closing edge for deletion
    Then the match requires the three edges of the original cycle
    And both rule panes show the original authored layout relative to its top-left position
    And the result preview shows the same authored positions with only the closing edge removed
    And the working graph still contains all three edges until I apply the rule
    When I apply the rule and export the complete graph
    Then the original three nodes and the two surviving directed edges keep their IDs and ports
    And the authored Feed line label remains


  Scenario: Delete a large visible selection and undo it once
    Given a working graph has 700 parallel connections and one unrelated node
    When I marquee-select the connections and their two endpoints and press Delete
    Then only the unrelated node remains
    When I undo once
    Then every original node and each distinct connection return
