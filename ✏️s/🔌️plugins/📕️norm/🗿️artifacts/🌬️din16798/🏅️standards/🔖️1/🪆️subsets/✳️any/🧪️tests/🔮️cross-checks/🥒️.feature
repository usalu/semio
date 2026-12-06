@capability-din16798-1-cross-check
@oracle-din16798-1-cross-check
@comparison-method-spread-v1
Feature: DIN EN 16798-1 comfort and ventilation reproduce the third-party cross-checks
  The independent oracle `🔮️oracles/🌐️cross-checks/🐍️.py` (scipy brentq for PMV and its inversion, scipy solve_ivp for the CO2 balance, IAPWS-IF97 vapour pressure) writes the vectors in `shared://🔮️cross-checks/🔣️.json`; the Python adapter projects the blessed quantity of each vector and the Rust adapter evaluates the production kernel on the same vector, so every row is compared by the feature's profile. A vector is named `<section>/<position>`.
  The vectors of the fixture sections `divergences` (the informational Table B.2 reference comparisons of the Rust source against the standard) and `bandEdges`, `adaptive`, `draught` and `saturation` document known differences or supporting quantities and are not asserted.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | pmv0 | pmv/0 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv1 | pmv/1 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv2 | pmv/2 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv3 | pmv/3 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv4 | pmv/4 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv5 | pmv/5 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv6 | pmv/6 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | pmv7 | pmv/7 | ISO 7730 Annex D | pmvIso7730Vapour | 5e-3 |
      | inv0 | inversion/0 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv1 | inversion/1 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv2 | inversion/2 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv3 | inversion/3 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv4 | inversion/4 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv5 | inversion/5 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv6 | inversion/6 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv7 | inversion/7 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv8 | inversion/8 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv9 | inversion/9 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv10 | inversion/10 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv11 | inversion/11 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv12 | inversion/12 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv13 | inversion/13 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv14 | inversion/14 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv15 | inversion/15 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv16 | inversion/16 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv17 | inversion/17 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv18 | inversion/18 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv19 | inversion/19 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv20 | inversion/20 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv21 | inversion/21 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv22 | inversion/22 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv23 | inversion/23 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv24 | inversion/24 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv25 | inversion/25 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv26 | inversion/26 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv27 | inversion/27 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv28 | inversion/28 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv29 | inversion/29 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv30 | inversion/30 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv31 | inversion/31 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv32 | inversion/32 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv33 | inversion/33 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv34 | inversion/34 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv35 | inversion/35 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv36 | inversion/36 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv37 | inversion/37 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv38 | inversion/38 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | inv39 | inversion/39 | DIN EN 16798-1 Table B.2 | referenceC | 5e-3 |
      | co2-0 | co2/0 | DIN EN 16798-1 Annex B.5 | flowM3H | 1e-6 |
      | co2-1 | co2/1 | DIN EN 16798-1 Annex B.5 | flowM3H | 1e-6 |
      | co2-2 | co2/2 | DIN EN 16798-1 Annex B.5 | flowM3H | 1e-6 |
