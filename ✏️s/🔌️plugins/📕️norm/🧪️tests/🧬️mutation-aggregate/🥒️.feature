@capability-norm-mutation-aggregate
@no-oracle-norm-editor-binding-laws
@comparison-ordered-json-v1
Feature: Every norm mutation is reachable through its schema aggregate
  The document, snapshot and diff schemas of the fifteen norm artifacts are valid JSON Schemas whose closed records declare every property they require, and each artifact's mutation aggregate admits every native leaf schema exactly once; an independent strict Ajv checks the metaschema and the external-branch shape.

  @id-validate-document-and-diff-schema-requirements
  @level-quick
  @mode-conformance
  Scenario: Validate document and diff schema requirements
    Given the artifact facets in the language-neutral mutation-aggregate fixture
    When each schema is checked against the JSON Schema metaschema
    Then required property names are unique
    And every closed record declares each property it requires

  @id-admit-every-native-leaf-exactly-once
  @level-quick
  @mode-conformance
  Scenario Outline: Admit every native leaf exactly once
    Given the artifact in the language-neutral mutation-aggregate fixture
    When its aggregate schema is compared with all local leaf schemas
    Then every leaf schema id occurs exactly once
    And every external tag requires only its own payload
    And the tag is the title of its payload schema

    Examples:
      | id | artifact |
      | en1990 | EN 1990 |
      | en1991 | EN 1991 |
      | en1992 | EN 1992 |
      | en1993 | EN 1993 |
      | en1994 | EN 1994 |
      | en1995 | EN 1995 |
      | en1996 | EN 1996 |
      | en1997 | EN 1997 |
      | en1998 | EN 1998 |
      | en1999 | EN 1999 |
      | din16798 | DIN 16798 |
      | din18599 | DIN 18599 |
      | din4108 | DIN 4108 |
      | iso16757 | ISO 16757 |
      | vdi3805 | VDI 3805 |

  @id-compare-every-native-kind
  @level-quick
  @mode-conformance
  Scenario Outline: Compare every native kind
    Given the mutation comparison case of the artifact in the language-neutral mutation-aggregate fixture
    When its feature outlines and spelled kind lists are read against the semantic kinds of the leaf descriptors
    Then no kind is left out of the comparison

    Examples:
      | id | artifact |
      | en1990 | EN 1990 |
      | en1991 | EN 1991 |
      | en1992 | EN 1992 |
      | en1993 | EN 1993 |
      | en1994 | EN 1994 |
      | en1995 | EN 1995 |
      | en1996 | EN 1996 |
      | en1997 | EN 1997 |
      | en1998 | EN 1998 |
      | en1999 | EN 1999 |
      | din16798 | DIN 16798 |
      | din18599 | DIN 18599 |
      | din4108 | DIN 4108 |
      | iso16757 | ISO 16757 |
      | vdi3805 | VDI 3805 |
