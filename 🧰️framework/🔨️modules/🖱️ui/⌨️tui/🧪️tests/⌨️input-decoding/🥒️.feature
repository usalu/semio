@capability-tui-input-decoding
@oracle-tui-input-decoding-readline
@comparison-ordered-json-v1
Feature: Terminal Input Decoding And Output Degradation
  The terminal target decodes raw terminal bytes into keys, pointer reports, pastes and focus changes
  and degrades painted frames to what the attached terminal renders. The shared fixture
  `shared://⌨️input-decoding/🔣️.json` lists every byte stream with the events it must produce and every
  environment with the capabilities it must detect.

  THE REFERENCE is Node's `readline` keypress decoder for the key streams, the WHATWG `TextDecoder`
  for the bracketed paste text, the `color-convert` library for the palette indices and a small model of
  the xterm control sequence specification for the pointer reports. The Rust subject is the `AnsiParser`,
  the click counter, the capability detection and the colour quantizer of `semio-ui-tui-terminal`.
  Where no library knows a rule (the escape timeout, terminal replies, click counting, the capability
  table) the oracle role answers with the committed specification vectors of the fixture.

  @id-key-sequences
  @level-fundamental
  @mode-differential
  Scenario: Keys decode the same in CSI, SS3 and modified forms
    Given the shared input decoding vectors that readline supports
    When arrow, home, end, function and tilde keys arrive as CSI, SS3 and modified sequences
    Then every vector projects to the key and modifier events that Node readline decodes, fed whole and byte by byte

  @id-pointer-reports
  @level-fundamental
  @mode-conformance
  Scenario: Pointer reports cover every button, motion, wheel and encoding
    Given the shared pointer vectors in SGR, X10 and urxvt encodings
    When buttons are pressed, dragged, released, moved without a button and the wheel turns in four directions
    Then motion without a button is a Move, buttons above the third are ignored and positions are zero based, as the xterm control sequence model decodes them

  @id-bracketed-paste
  @level-fundamental
  @mode-differential
  Scenario: Bracketed paste is decoded once as UTF-8
    Given a bracketed paste containing multi-byte text, line breaks and escape bytes
    When the parser decodes it in one feed or byte by byte
    Then exactly one paste event carries the exact text that a TextDecoder produces

  @id-decoding-vectors
  @level-fundamental
  @mode-conformance
  Scenario: Control bytes, Alt prefixes, keypad keys, terminal replies and long pastes keep their identity
    Given every shared decoding vector
    When the parser has decoded it in one feed or byte by byte and the escape timeout has passed
    Then every vector projects to its listed events and leaves no partial input behind

  @id-click-counting
  @level-quick
  @mode-conformance
  Scenario: Consecutive presses count as double and triple clicks
    Given presses of one button on one cell
    When they arrive within 400 milliseconds of each other
    Then the click count rises to three and starts again, and a different cell or button restarts it

  @id-capabilities
  @level-quick
  @mode-conformance
  Scenario: Capabilities follow the terminal environment
    Given COLORTERM, TERM, TERM_PROGRAM, WT_SESSION, KITTY_WINDOW_ID, VTE_VERSION, NO_COLOR and the locale variables
    When the backend detects what the attached terminal can do
    Then colour depth, glyph repertoire and synchronized output equal the shared table

  @id-colour-quantization
  @level-fundamental
  @mode-differential
  Scenario: Colours degrade to the terminal depth
    Given truecolor frames
    When a terminal supports 256 colours or 16 colours
    Then the frame uses the palette indices that the color-convert library independently produces
