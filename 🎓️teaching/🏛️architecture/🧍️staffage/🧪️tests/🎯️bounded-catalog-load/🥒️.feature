@capability-staffage-bounded-catalog-load
@oracle-python-jsonschema-staffage-catalog-load
@comparison-ordered-json-v1
Feature: A command or a suite reads only the catalog assets it names
  The catalog holds 774 MB of JSON, parsed about 4 GB, with up to 23 MB for one asset. A process that needs one figure must never parse the other documents, and a pass over every asset must hold one asset at a time.

  THE REFERENCE is a catalog folder whose other asset documents are not JSON at all: any read of them fails. python-jsonschema, which shares no code with ajv or the loader, builds the same folder, parses only the document it names, judges it against `semio.staffage/v2` and shows that the other document cannot be parsed.

  @id-one-asset-load
  @level-quick
  @mode-differential
  Scenario: One asset of a catalog is loaded alone
    Given a catalog folder with the document of `tealight` and a second folder whose document is not JSON
    When the loader is asked for `tealight`
    Then it returns `tealight` and never opens the other document

  @id-export-command
  @level-quick
  @mode-differential
  Scenario: An export command reads the asset it exports alone
    Given the same catalog folder
    When the drawing of `tealight` is prepared by the export command
    Then the command succeeds without opening the other document

  @id-lazy-pass
  @level-quick
  @mode-differential
  Scenario: A pass over the catalog is lazy
    Given the same catalog folder
    When the stream is advanced to its first asset and stopped
    Then no later document has been opened
