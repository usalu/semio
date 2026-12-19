@capability-highrise-assignment
@oracle-ajv
@oracle-mathjs
@oracle-d3-array
@comparison-ordered-json-v1
Feature: One bilingual brief specifies the individual parametric design of a modular high-rise
  The language-neutral v1 fixture specifies an individual high-rise aggregation of the façade modules
  of Assignment 1 with a base variant and three façade variants, a dMA and an NGS part, the Pareto
  comparison of heating demand and cooling load, the four cover towers and the individual submission files.
  ajv validates the versioned schema, mathjs independently evaluates counts, and d3-array independently
  enumerates file names, tower modules and the Pareto front, and mathjs evaluates the glazing ratios. None of these references reads the document implementation.

  @id-composition
  @level-fundamental
  @mode-differential
  Scenario: Four variants and four elevations make eleven images and twenty-two files
    Given the base variant and variants one to three and the elevations north, east, south and west
    Then the archive holds eleven images: the sectional axonometry, the aggregation logic, four variant mini axonometries, four elevations and the energy axonometry
    And it holds five GLB models, one per variant and the energy axonometry
    And it holds four performance CSV files in the format of Assignment 1, one per evaluated variant
    And it holds the layout PDF and the Grasshopper model, twenty-two files in all

  @id-pareto
  @level-fundamental
  @mode-differential
  Scenario: A variant is Pareto-optimal unless another is at least as good in both objectives and better in one
    Given heating demand and cooling load of the base variant and three variants
    Then the variant beaten in both objectives by the base variant is not Pareto-optimal
    And pairwise dominance agrees with an independent sort-and-sweep of the front

  @id-tower
  @level-fundamental
  @mode-differential
  Scenario: The cover shows the base variant and three façade variants as four towers of identical massing
    Given the TikZ cover drawing shared by both languages
    Then it draws one tower per variant zero to three from a single segment list
    And every tower stacks 158 modules in three segments with setbacks, 632 modules in all
    And all 158 modules of a tower carry the accent colour of the energy evaluation
    And the towers differ only in façade parameters: glazing inset, sill and head, overhang depth and lamella depth
    And the base variant glazes 33 percent of a module face, variant one 64 percent, variant two adds overhangs and variant three vertical lamellae
    And the drawing holds no text at all: no nodes, labels or other text elements
    And one placement list sets 102 handcrafted staffage elements of 23 kinds in the same projection and true scale
    And the kinds are nine human poses, five tree species, three cars, a tram, bicycles, benches, lamps, bollards and planters

  @id-submission
  @level-fundamental
  @mode-differential
  Scenario: Variant images, models and performance files run from Variante0 to Variante3
    Given variants zero to three and the four German elevation names
    Then the image names run from Nachname_Hochhaus_Variante0.png to Nachname_Hochhaus_Variante3.png and Nachname_AnsichtNord.png to Nachname_AnsichtWest.png
    And the model names run from Nachname_Hochhaus_Variante0.glb to Nachname_Hochhaus_Variante3.glb, followed by Nachname_Hochhaus_EnergieAxo.glb
    And the performance file names run from Nachname_Hochhaus_Variante0.csv to Nachname_Hochhaus_Variante3.csv

  @id-languages
  @level-fundamental
  @mode-conformance
  Scenario: English and German documents share one structure
    Given separate English and German documents using the assignment class
    Then both open with the assignment cover: the four-tower drawing, four facts, the dMA and NGS partner windows and the LUH logo
    And both use the same five headings, four titled tables and table row counts
    And the workflow table lists parts A and B with their subjects
    And the energy balance table has one column per variant
    And every submission file name is set in monospace
    And heating demand is given in kWh/(m²·a) and cooling load only in W/m², both per usable floor area
    And the energy balance table carries a row for the usable floor area factor
    And the submission rows sit under the groups layout, layout drawings and models and data in the fixture order
    And the submission date appears in each language's notation

  @id-courseOwnership
  @level-fundamental
  @mode-differential
  Scenario: The course publishes the high-rise assignment from its authored leaf
    Given the Architecture course Parametric topic
    Then the assignment leaf holds both language mains, contents, the shared tower drawing and the light and dark LUH logos
    And each localized download names its course-owned producer and publication
    And the dev, dev-site and build targets depend on both producers
