@capability-highrise-assignment
@oracle-ajv
@oracle-mathjs
@oracle-d3-array
@comparison-ordered-json-v1
Feature: One bilingual brief specifies the individual parametric design of a modular high-rise
  The language-neutral v1 fixture specifies an individual high-rise aggregation of the façade modules
  of Assignment 1 with a base type and three façade variants, a dMA and an NGS part, the Pareto
  comparison of heating demand and cooling load, the cover tower and the individual submission files.
  ajv validates the versioned schema, mathjs independently evaluates counts, and d3-array independently
  enumerates file names, tower modules and the Pareto front. None of these references reads the document implementation.

  @id-composition
  @level-fundamental
  @mode-differential
  Scenario: Four variants and four elevations make ten images and sixteen files
    Given the base type and variants one to three and the elevations north, east, south and west
    Then the archive holds ten images: the sectional axonometry, the aggregation logic, four variant mini axonometries and four elevations
    And it holds four Excel workbooks, one per variant, the layout PDF and the Grasshopper model, sixteen files in all

  @id-pareto
  @level-fundamental
  @mode-differential
  Scenario: A variant is Pareto-optimal unless another is at least as good in both objectives and better in one
    Given heating demand and cooling load of the base type and three variants
    Then the variant beaten in both objectives by the base type is not Pareto-optimal
    And pairwise dominance agrees with an independent sort-and-sweep of the front

  @id-tower
  @level-fundamental
  @mode-differential
  Scenario: The cover tower stacks three segments and highlights the evaluated lower segment
    Given the TikZ cover drawing shared by both languages
    Then it stacks 158 modules in three segments with setbacks
    And only the lower segment of 72 modules carries the accent colour of the energy evaluation

  @id-submission
  @level-fundamental
  @mode-differential
  Scenario: Variant files run from Variante0 to Variante3 as image and as workbook
    Given variants zero to three and the four German elevation names
    Then the image names run from Nachname_Hochhaus_Variante0.png to Nachname_Hochhaus_Variante3.png and Nachname_AnsichtNord.png to Nachname_AnsichtWest.png
    And the workbook names run from Nachname_Hochhaus_Variante0.xlsx to Nachname_Hochhaus_Variante3.xlsx

  @id-languages
  @level-fundamental
  @mode-conformance
  Scenario: English and German documents share one structure
    Given separate English and German documents using the assignment class
    Then both open with the assignment cover: the tower drawing, four facts, the dMA and NGS partner windows and the LUH logo
    And both use the same five headings, four titled tables and table row counts
    And the workflow table lists parts A and B with their subjects
    And the energy balance table has one column per variant
    And every submission file name is set in monospace
    And the submission date appears in each language's notation

  @id-courseOwnership
  @level-fundamental
  @mode-differential
  Scenario: The course publishes the high-rise assignment from its authored leaf
    Given the Architecture course Parametric topic
    Then the assignment leaf holds both language mains, contents, the shared tower drawing and the light and dark LUH logos
    And each localized download names its course-owned producer and publication
    And the dev, dev-site and build targets depend on both producers
