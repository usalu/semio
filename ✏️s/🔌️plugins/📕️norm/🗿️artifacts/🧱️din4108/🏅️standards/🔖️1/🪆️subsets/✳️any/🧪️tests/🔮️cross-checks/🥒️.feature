@capability-din4108-1-cross-check
@oracle-din4108-1-cross-check
@comparison-numerical-v1
Feature: DIN 4108 U-value, temperature factor and Glaser checks reproduce the third-party cross-checks
  The independent oracle `🔮️oracles/🌐️cross-checks/🐍️.py` (exact fractions per EN ISO 6946 6.7.2, scipy brentq, IAPWS-IF97 and R14-08 vapour pressure, ISO 13788 condensation-plane iteration) writes the vectors in `shared://🔮️cross-checks/🔣️.json`; the Python adapter projects the blessed quantity of each vector and the Rust adapter evaluates the production kernel on the same vector, so every row is compared by the feature's profile.
  A vector is named `<section>/<id>`. The Rust source reproduces the standard: R_si 0.25 m2K/W for f_Rsi, EN ISO 6946 6.7.2 for every inhomogeneous layer, DIN 4108-3:2018 Annex A climate and the flux g = (p_i - p_c)/Z in seconds. `combinedMethodApplicable` is 1 when the upper and lower limit differ by at most 1.5 and 0 otherwise, `passes` is 1 when the temperature factor reaches 0.70.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | u0 | uValues/fixture:etics-wall | EN ISO 6946 | rTotal | 1e-9 |
      | u1 | uValues/fixture:roof-upward-heat-flow | EN ISO 6946 | rTotal | 1e-9 |
      | u2 | uValues/fixture:floor-on-ground | EN ISO 6946 | rTotal | 1e-9 |
      | u3 | uValues/fixture:timber-studs-in-insulation | EN ISO 6946 | rTotal | 1e-9 |
      | u4 | uValues/two-inhomogeneous-layers-different-fractions | EN ISO 6946 | rTotal | 1e-9 |
      | u5 | uValues/rafter-roof-single-inhomogeneous-layer | EN ISO 6946 | rTotal | 1e-9 |
      | u6 | uValues/upper-lower-ratio-above-1-5 | EN ISO 6946 | rTotal | 1e-9 |
      | u7 | uValues/mortar-joints-brick-wall | EN ISO 6946 | rTotal | 1e-9 |
      | ratio0 | uValues/fixture:etics-wall | EN ISO 6946 6.7.2 | combinedMethodApplicable | 1e-9 |
      | ratio4 | uValues/two-inhomogeneous-layers-different-fractions | EN ISO 6946 6.7.2 | combinedMethodApplicable | 1e-9 |
      | ratio6 | uValues/upper-lower-ratio-above-1-5 | EN ISO 6946 6.7.2 | combinedMethodApplicable | 1e-9 |
      | frsi0 | fRsi/etics-wall | DIN 4108-2 | fRsi | 1e-12 |
      | frsi0 | fRsi/etics-wall | DIN 4108-2 | passes | 1e-12 |
      | frsi1 | fRsi/bare-concrete-lintel | DIN 4108-2 | fRsi | 1e-12 |
      | frsi1 | fRsi/bare-concrete-lintel | DIN 4108-2 | passes | 1e-12 |
      | frsi2 | fRsi/thin-frame | DIN 4108-2 | fRsi | 1e-12 |
      | frsi2 | fRsi/thin-frame | DIN 4108-2 | passes | 1e-12 |
      | frsi3 | fRsi/roof | DIN 4108-2 | fRsi | 1e-12 |
      | frsi3 | fRsi/roof | DIN 4108-2 | passes | 1e-12 |
      | frsi4 | fRsi/marginal-wall | DIN 4108-2 | fRsi | 1e-12 |
      | frsi4 | fRsi/marginal-wall | DIN 4108-2 | passes | 1e-12 |
      | min0 | fRsiMinimum/reference | DIN 4108-2 | fRsiMinimum | 1e-12 |
      | min1 | fRsiMinimum/warm-humid | DIN 4108-2 | fRsiMinimum | 1e-12 |
      | min2 | fRsiMinimum/cool-dry | DIN 4108-2 | fRsiMinimum | 1e-12 |
      | min3 | fRsiMinimum/hot-wet | DIN 4108-2 | fRsiMinimum | 1e-12 |
      | glaser0-cond | glaser/etics-no-condensation | DIN 4108-3 Annex A | reference.condensedKgM2 | 1e-9 |
      | glaser0-evap | glaser/etics-no-condensation | DIN 4108-3 Annex A | reference.evaporatedKgM2 | 1e-9 |
      | glaser1-cond | glaser/vapour-tight-outside | DIN 4108-3 Annex A | reference.condensedKgM2 | 1e-9 |
      | glaser1-evap | glaser/vapour-tight-outside | DIN 4108-3 Annex A | reference.evaporatedKgM2 | 1e-9 |
      | glaser2-cond | glaser/interior-insulated-brick | DIN 4108-3 Annex A | reference.condensedKgM2 | 1e-9 |
      | glaser2-evap | glaser/interior-insulated-brick | DIN 4108-3 Annex A | reference.evaporatedKgM2 | 1e-9 |
      | glaser3-cond | glaser/flat-roof-vapour-barrier-inside | DIN 4108-3 Annex A | reference.condensedKgM2 | 1e-9 |
      | glaser3-evap | glaser/flat-roof-vapour-barrier-inside | DIN 4108-3 Annex A | reference.evaporatedKgM2 | 1e-9 |
      | glaser4-cond | glaser/timber-wall-osb-outside | DIN 4108-3 Annex A | reference.condensedKgM2 | 1e-9 |
      | glaser4-evap | glaser/timber-wall-osb-outside | DIN 4108-3 Annex A | reference.evaporatedKgM2 | 1e-9 |
