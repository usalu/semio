@capability-din16798-1-comfort
@oracle-din16798-1-comfort-independent
@comparison-numerical-v1
Feature: DIN EN 16798-1 comfort and ventilation closed forms reproduce the independent oracle
  The Python oracle `🐍️.py` beside this file (ISO 7730 Annex D fixed point cross-checked by a bisection of the clothing heat balance, the adaptive comfort bands of Annex B.2, the outdoor-air rates of Tables B.6 and B.7 and the CO2 limits of Table B.5 with the national absolute limits) recomputes every vector of `shared://🌡️comfort-vectors/🔣️.json`; the Rust adapter evaluates the production check kernels on the same vector, so every row is compared by the feature's profile. A vector is named `<section>/<position>`.
  `boundsPresent` is 1 when the adaptive band has limits at the outdoor temperature and 0 outside its scope. The PMV checks of the example documents (utilisation equal to the absolute oracle vote over the category limit) are asserted by the unit test `the_pmv_checks_of_the_example_documents_report_the_oracle_vote` of the checks crate, because the example documents exist only as Rust constructors.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | pmv0 | pmv/0 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv1 | pmv/1 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv2 | pmv/2 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv3 | pmv/3 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv4 | pmv/4 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv5 | pmv/5 | ISO 7730 Annex D | pmv | 1e-5 |
      | pmv6 | pmv/6 | ISO 7730 Annex D | pmv | 1e-5 |
      | centre0 | adaptive/0 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present0 | adaptive/0 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre1 | adaptive/1 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present1 | adaptive/1 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre2 | adaptive/2 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present2 | adaptive/2 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre3 | adaptive/3 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present3 | adaptive/3 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre4 | adaptive/4 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present4 | adaptive/4 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre5 | adaptive/5 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present5 | adaptive/5 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre6 | adaptive/6 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present6 | adaptive/6 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre7 | adaptive/7 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present7 | adaptive/7 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre8 | adaptive/8 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present8 | adaptive/8 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower8 | adaptive/8 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper8 | adaptive/8 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre9 | adaptive/9 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present9 | adaptive/9 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower9 | adaptive/9 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper9 | adaptive/9 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre10 | adaptive/10 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present10 | adaptive/10 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower10 | adaptive/10 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper10 | adaptive/10 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre11 | adaptive/11 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present11 | adaptive/11 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre12 | adaptive/12 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present12 | adaptive/12 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower12 | adaptive/12 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper12 | adaptive/12 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre13 | adaptive/13 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present13 | adaptive/13 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower13 | adaptive/13 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper13 | adaptive/13 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre14 | adaptive/14 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present14 | adaptive/14 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower14 | adaptive/14 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper14 | adaptive/14 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre15 | adaptive/15 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present15 | adaptive/15 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre16 | adaptive/16 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present16 | adaptive/16 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower16 | adaptive/16 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper16 | adaptive/16 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre17 | adaptive/17 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present17 | adaptive/17 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower17 | adaptive/17 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper17 | adaptive/17 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre18 | adaptive/18 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present18 | adaptive/18 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower18 | adaptive/18 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper18 | adaptive/18 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre19 | adaptive/19 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present19 | adaptive/19 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre20 | adaptive/20 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present20 | adaptive/20 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower20 | adaptive/20 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper20 | adaptive/20 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre21 | adaptive/21 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present21 | adaptive/21 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower21 | adaptive/21 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper21 | adaptive/21 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre22 | adaptive/22 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present22 | adaptive/22 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | lower22 | adaptive/22 | DIN EN 16798-1 Figure B.1 | lower | 1e-9 |
      | upper22 | adaptive/22 | DIN EN 16798-1 Figure B.1 | upper | 1e-9 |
      | centre23 | adaptive/23 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present23 | adaptive/23 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre24 | adaptive/24 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present24 | adaptive/24 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre25 | adaptive/25 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present25 | adaptive/25 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre26 | adaptive/26 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present26 | adaptive/26 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre27 | adaptive/27 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present27 | adaptive/27 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre28 | adaptive/28 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present28 | adaptive/28 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre29 | adaptive/29 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present29 | adaptive/29 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre30 | adaptive/30 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present30 | adaptive/30 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | centre31 | adaptive/31 | DIN EN 16798-1 Figure B.1 | centre | 1e-9 |
      | present31 | adaptive/31 | DIN EN 16798-1 Figure B.1 | boundsPresent | 1e-9 |
      | persons0 | ventilation/0 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building0 | ventilation/0 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons1 | ventilation/1 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building1 | ventilation/1 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons2 | ventilation/2 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building2 | ventilation/2 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons3 | ventilation/3 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building3 | ventilation/3 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons4 | ventilation/4 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building4 | ventilation/4 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons5 | ventilation/5 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building5 | ventilation/5 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons6 | ventilation/6 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building6 | ventilation/6 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons7 | ventilation/7 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building7 | ventilation/7 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons8 | ventilation/8 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building8 | ventilation/8 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons9 | ventilation/9 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building9 | ventilation/9 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons10 | ventilation/10 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building10 | ventilation/10 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | persons11 | ventilation/11 | DIN EN 16798-1 Tables B.6 and B.7 | persons | 1e-9 |
      | building11 | ventilation/11 | DIN EN 16798-1 Tables B.6 and B.7 | building | 1e-9 |
      | co2-0 | co2/0 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-1 | co2/1 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-2 | co2/2 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-3 | co2/3 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-4 | co2/4 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-5 | co2/5 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-6 | co2/6 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-7 | co2/7 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-8 | co2/8 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-9 | co2/9 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-10 | co2/10 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-11 | co2/11 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-12 | co2/12 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-13 | co2/13 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-14 | co2/14 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-15 | co2/15 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-16 | co2/16 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-17 | co2/17 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-18 | co2/18 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-19 | co2/19 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-20 | co2/20 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-21 | co2/21 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-22 | co2/22 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |
      | co2-23 | co2/23 | DIN EN 16798-1 Table B.5 | limit_above | 1e-9 |

  @id-published-example
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the worked example <example> equals its published value
    Given the worked example "<example>" with its published inputs
    When the quantity "<quantity>" is evaluated
    Then it equals <expected> within relative tolerance <tolerance>
    Examples:
      | id | example | quantity | expected | tolerance |
      | d1-0 | iso7730_table_d1/0 | pmv | -0.75 | 2e-2 |
      | d1-1 | iso7730_table_d1/1 | pmv | 0.77 | 2e-2 |
      | d1-2 | iso7730_table_d1/2 | pmv | -0.6 | 2e-2 |
      | d1-3 | iso7730_table_d1/3 | pmv | -0.3 | 2e-2 |
