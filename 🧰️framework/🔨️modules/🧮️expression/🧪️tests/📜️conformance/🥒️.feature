@capability-expression-typed-dimensions
@oracle-expression-python-ast-networkx
@comparison-ordered-json-v1
Feature: Typed Dimensional Expressions
  Formulas are closed expression trees over numbers, lengths, angles, areas, volumes, booleans and text. Every implementation agrees on
  their text syntax, on the dimension of every node, on the value in SI base units and on the order in which named parameters resolve.
  The reference is Python: its own grammar through the standard ast module, its math and decimal modules, networkx for the layered order
  of parameters and jsonschema for the tree schema. Numeric magnitudes are projected rounded to twelve significant digits. The rows live in
  the shared syntax, kind, evaluation and parameter fixtures, each carrying a Python rendering of its expression.

  @id-syntax-trees
  @level-quick
  @mode-differential
  Scenario: Text Syntax Parses to the Same Tree as Python's Own Grammar
    Given the syntax fixtures shared://🔤️syntax/🔣️.json
    When every natural-language source with a token-level Python translation is parsed by both
    Then the trees are identical, so precedence, associativity and unary minus on powers match, and every tree is valid under the tree schema

  @id-canonical-text
  @level-quick
  @mode-conformance
  Scenario: Canonical Text Is a Fixed Point of Parsing and Printing
    Given the syntax fixtures shared://🔤️syntax/🔣️.json, whose canonical text no third-party library prints
    When every source is parsed, printed and the canonical text is parsed and printed again
    Then the canonical text equals the committed one, parses to the same tree and prints to itself

  @id-syntax-errors
  @level-quick
  @mode-conformance
  Scenario: Syntax Errors Carry a Code and a Character Span
    Given the syntax fixtures shared://🔤️syntax/🔣️.json
    When every erroneous source of the syntax fixtures is parsed
    Then each failure has the committed code, start and end

  @id-kinds
  @level-quick
  @mode-differential
  Scenario: Dimensions Follow the Physical Quantities
    Given the parameters of the kind fixtures shared://📏️kinds/🔣️.json
    When the kind of every case is inferred by the implementation and by the Python reference
    Then both report the same kind or the same first error with the same node path

  @id-values
  @level-quick
  @mode-differential
  Scenario: Values Are Computed in SI Base Units with Tolerant Comparison and Lazy Logic
    Given the fixed environments of the evaluation fixtures shared://🧮️evaluation/🔣️.json
    When every evaluation case is evaluated by the implementation and by the Python reference
    Then both report the same kind and a value within twelve significant digits, or the same error code and node path

  @id-parameters
  @level-quick
  @mode-differential
  Scenario: Parameter Sets Resolve in a Deterministic Layered Order with Cycles and Overrides
    Given the parameter fixtures shared://🕸️parameters/🔣️.json
    When every parameter case is resolved by the implementation and by the Python reference using networkx
    Then both list the same evaluation order, the same values and the same errors
    And every member of a cycle fails with the sorted member list and every dependant names its first failed dependency
    And an unknown override fails with unknown-override while dependants see the overriding formula
