@capability-thesis-declaration
@oracle-ajv
@comparison-ordered-json-v1
Feature: Academic thesis declarations
  Thesis authors explicitly choose English or German and a document theme.
  Bachelor, master, doctoral and custom theses share academic metadata.
  Every declaration is admitted by the owned validator exactly when the independent AJV validator admits it.

  @id-schema-admission
  @level-quick
  @mode-differential
  Scenario: Schema and independent validator agree
    Given every language-neutral thesis declaration fixture
    When the owned validator and AJV evaluate each declaration
    Then both return the fixture validity
    And custom degrees require a nonempty authored thesis heading
    And the public schema is the owned schema

  @id-preamble-inference
  @level-quick
  @mode-differential
  Scenario: Safe preamble inference
    Given every shared thesis preamble fixture
    When the thesis preamble is inferred
    Then the output equals the language-neutral expected TeX
    And metadata characters remain literal text

  @id-invalid-metadata-refused
  @level-quick
  @mode-error
  Scenario: Invalid metadata cannot emit TeX
    Given every invalid thesis declaration fixture
    When a thesis preamble is requested
    Then inference fails before emitting TeX

  @id-latex-interface-keys
  @level-quick
  @mode-conformance
  Scenario: Inferred metadata keys belong to the thesis LaTeX interface
    Given every shared thesis preamble fixture
    When its metadata keys are compared with the thesis package
    Then every key is defined by the package

  @id-required-only-declarations
  @level-quick
  @mode-differential
  Scenario: Required-only declarations are admitted
    Given English master and German doctoral declarations with only required metadata
    When the owned validator and AJV evaluate each declaration
    Then both admit it

  @id-bare-test-declarations
  @level-quick
  @mode-differential
  Scenario: Bare test declarations follow the native issuer schema
    Given a schema-admitted native build caller grant for the exact thesis rendering and publication targets
    When the owned validator and AJV evaluate each envelope
    Then both admit it with the exact requested scopes

  @id-command-ownership
  @level-quick
  @mode-differential
  Scenario: Preserve Document Class Command Ownership
    Given a thesis using the KOMA document class
    When its academic shorthand commands are declared
    Then making a dedication uses makededication
    And the Dedication environment remains available
    And the document class dedication command is not redeclared

  @id-private-owner-inputs
  @level-quick
  @mode-differential
  Scenario: Private Native Birth Uses Declared Real Owner Sources
    Given exact live owner registry and Print project manifest snapshot inputs
    When the native issuer resolves the exact thesis rendering target
    Then its selected owner and target equal the neutral fixture
    And only those two declared metadata sources are read
    And consumed metadata retains original source hashes

  @id-rendering-matrix
  @level-long
  @mode-differential
  Scenario: Actual academic documents retain their metadata and structure
    Given each English and German bachelor, master, doctoral and custom thesis in both themes
    When the production compiler renders the authored declaration under genuine private native authority
    Then the independent PDF reader finds the authored academic metadata and localized thesis heading
    And front matter, abstract languages, declaration and research body remain readable
    And the compiler refuses missing language, missing level, invalid level and a missing custom heading
    And Roman and Arabic page numbering and the caller section depth follow the matter transitions
    And setup and optional declaration bodies, dedication and abbreviation headings appear exactly once
    And minimal declarations omit optional cover windows
    And Abstract and Kurzfassung restore the document language

  @id-publication-products
  @level-long
  @mode-differential
  Scenario: Registered thesis and doctoral templates publish actual products
    Given a declared native grant naming the thesis and doctoral build targets
    When the production publisher compiles each registered template
    Then its exact light and dark PDFs are retained under their real producer IDs
    And the independent PDF reader consumes the expected academic content
