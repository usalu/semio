@capability-staffage-reference-environment
@oracle-ajv-noble-staffage-reference-environment
@comparison-ordered-json-v1
Feature: Reference environment of an asset
  An asset may declare the ambient case its standalone thermal previews use. The export command line takes it by default and an explicit preset overrides it. Without either, the asset's own thermal environment applies.

  THE REFERENCE is ajv on the schema, the catalog and environment JSON read directly, and the library path itself (`solveThermalAt` with an explicit environment and `depict`) hashed with @noble/hashes: the command line output must equal it byte for byte.

  @id-declaration-schema
  @level-quick
  @mode-differential
  Scenario: The declaration is optional, a slug or an inline environment
    Given the schema of the thermal model
    When ajv validates a preset slug, an inline environment, a text that is no slug and a partial environment
    Then the first two fit and the last two do not

  @id-collector-declares
  @level-quick
  @mode-differential
  Scenario: The collector is sunny by declaration
    Given the solar thermal collector and the tealight
    When their declarations are read
    Then the collector declares the existing preset "summer-heatwave-calm" and the tealight declares none

  @id-validation
  @level-quick
  @mode-differential
  Scenario: A reference environment that names no preset is unresolved
    Given a reference environment that names no preset
    Then the validator reports an unresolved reference at "thermal.referenceEnvironment" and accepts an inline environment and a missing environment document

  @id-precedence
  @level-quick
  @mode-differential
  Scenario: An explicit preset wins over the declaration and the declaration over nothing
    Given the collector, an explicit preset and the tealight
    When the thermal environment is resolved
    Then the explicit preset wins, then the declaration, and without either the asset's own environment applies

  @id-unknown-preset
  @level-quick
  @mode-differential
  Scenario: An unknown preset is refused naming the known ones
    Given the preset "nope"
    When it is resolved
    Then the refusal names the known presets

  @id-sunlit-absorber
  @level-quick
  @mode-differential
  Scenario: The sunlit absorber is warmer than under its sunless default
    Given the collector under 900 W/m2 and under its sunless default
    When the thermal field is solved
    Then the absorber is more than ten kelvin warmer

  @id-command-line
  @level-quick
  @mode-differential
  Scenario: --environment is parsed and refused outside the thermal view
    Given --environment with the thermal view and with another view
    When the arguments are parsed
    Then the preset is read and the other view is refused naming the flag

  @id-default-export
  @level-quick
  @mode-differential
  Scenario: Without --environment the declaration is used
    Given the collector exported in the thermal view without --environment
    When the drawing is compared with the library drawing under the declared preset
    Then they are equal

  @id-override-export
  @level-quick
  @mode-differential
  Scenario: An explicit preset overrides the declaration
    Given the same export with --environment "office-neutral"
    When the drawing is compared with the library drawing under "office-neutral"
    Then they are equal and differ from the default drawing

  @id-undeclared-export
  @level-quick
  @mode-differential
  Scenario: No declaration, no flag
    Given the tealight declares no reference environment
    When it is exported in the thermal view
    Then the drawing equals the library drawing under its own thermal environment

  @id-unknown-environment-flag
  @level-quick
  @mode-differential
  Scenario: An unknown --environment is refused
    Given --environment "nope"
    When the collector is exported
    Then the command refuses and names the unknown preset
