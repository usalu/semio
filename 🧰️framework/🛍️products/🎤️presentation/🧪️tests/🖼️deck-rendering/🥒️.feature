@capability-presentation-deck-rendering
@oracle-presentation-lxml-html5lib
@oracle-input-subject-raw
@comparison-ordered-json-v1
Feature: A deck opens inside its host and renders its intro slides as morphing arrangements
  The React deck mounts reveal.js inside the element its host gives it: the reveal root takes the whole width of
  that host and a height of 100dvh, so the slide controls follow the visible viewport height as the browser bars
  move. The intro of a deck expands into seven slides that reveal.js auto-animates; every element that morphs
  carries a stable data-id, the author marks and the affiliation rows mute what is not current, and the intro
  headings use the title and secondary morph sizes instead of fit-text.

  The subject mounts the real PresentationDeck in a jsdom window and answers a committed list of XPath queries
  against the live DOM, handing the serialized markup to the reference as its raw output. The reference is lxml
  over html5lib: html5lib parses that markup with the HTML5 tree-building algorithm and libxml2 evaluates the same
  XPath queries, so the counts and the text facts are read by an engine that shares no code with jsdom, React or
  the deck. The committed expectation of every query is asserted by both roles as well.

  @id-deck-fits-its-host
  @level-quick
  @mode-differential
  Scenario: A deck opens inside a host panel
    Given the committed decks and queries shared://🖼️deck-rendering/🔣️.json
    When the expanded intro deck is mounted inside a host panel narrower than the browser window
    Then the deck fits the width of its host
    And the slide controls follow the visible viewport height as the browser bars move
    And the stylesheet keeps the interactive arrangements visible and the intro headings unspaced

  @id-flow-slides-stay-interactive
  @level-quick
  @mode-differential
  Scenario: Intro flow slides stay centered while enabling interactive dispositions
    Given the committed decks and queries shared://🖼️deck-rendering/🔣️.json
    When the intro deck is mounted without surface chrome
    Then every morph slide is an interactive intro arrangement without a canvas or a surface
    And reveal auto-animates the unmatched layering of the intro morph slides

  @id-intro-morph-dom
  @level-quick
  @mode-differential
  Scenario: The intro morph DOM follows each arrangement
    Given the committed decks and queries shared://🖼️deck-rendering/🔣️.json
    When the layered and the marked intro decks are mounted without surface chrome
    Then the description slide is muted and every slide carries its own morph elements
    And the author marks and the affiliation rows mute what is not current

  @id-morph-text-sizes
  @level-quick
  @mode-differential
  Scenario: Title and secondary morph text sizes apply on the intro slides
    Given the committed decks and queries shared://🖼️deck-rendering/🔣️.json
    When the intro deck with marked authors is mounted without surface chrome
    Then titles use the title size and descriptions and goals the secondary size
