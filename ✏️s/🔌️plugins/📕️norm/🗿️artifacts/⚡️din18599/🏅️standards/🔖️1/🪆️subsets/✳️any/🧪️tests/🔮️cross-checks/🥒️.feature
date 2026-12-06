@capability-din18599-1-cross-check
@oracle-din18599-1-cross-check
@comparison-numerical-v1
Feature: DIN V 18599-2 monthly balance reproduces the third-party cross-checks
  The independent oracle `🔮️oracles/🌐️cross-checks/🐍️.py` (mpmath at 50 digits for the utilisation factor, EN ISO 13790 monthly method with a = a0 + tau / tau0 and calendar month hours) writes the vectors in `shared://🔮️cross-checks/🔣️.json`; the Python adapter projects the blessed quantity of each vector and the Rust adapter evaluates the production monthly balance on the same vector, so every row is compared by the feature's profile. A vector is named `<section>/<position>`, or `<section>` for an object.
  The reference zone of the fixture is the zone `z1` of 120 m2 with the six envelope elements, the ventilation system and the monthly climate of the fixture. The solar-dependent quantities of the monthly rows (Q_s, eta, Q_H and Q_C) are not asserted: the oracle weights the horizontal irradiance by a simplified orientation law while the production balance uses the Potsdam irradiance geometry of DIN V 18599-10 Table E.6, so only the solar-independent quantities Q_T, Q_V and Q_i, the loss coefficients and the numerical parameter a, and the zero-gain demand Q_H = Q_T + Q_V are compared. The fixture section `divergences` is empty.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | eta-h0 | utilisationFactor/0 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h1 | utilisationFactor/1 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h2 | utilisationFactor/2 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h3 | utilisationFactor/3 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h4 | utilisationFactor/4 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h5 | utilisationFactor/5 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h6 | utilisationFactor/6 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h7 | utilisationFactor/7 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h8 | utilisationFactor/8 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h9 | utilisationFactor/9 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h10 | utilisationFactor/10 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h11 | utilisationFactor/11 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h12 | utilisationFactor/12 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h13 | utilisationFactor/13 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h14 | utilisationFactor/14 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h15 | utilisationFactor/15 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h16 | utilisationFactor/16 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h17 | utilisationFactor/17 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h18 | utilisationFactor/18 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h19 | utilisationFactor/19 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h20 | utilisationFactor/20 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h21 | utilisationFactor/21 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h22 | utilisationFactor/22 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h23 | utilisationFactor/23 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h24 | utilisationFactor/24 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h25 | utilisationFactor/25 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h26 | utilisationFactor/26 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h27 | utilisationFactor/27 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h28 | utilisationFactor/28 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h29 | utilisationFactor/29 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h30 | utilisationFactor/30 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h31 | utilisationFactor/31 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h32 | utilisationFactor/32 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h33 | utilisationFactor/33 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-h34 | utilisationFactor/34 | EN ISO 13790 12.2.1.1 | etaHeating | 1e-9 |
      | eta-c0 | utilisationFactor/0 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c1 | utilisationFactor/1 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c2 | utilisationFactor/2 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c3 | utilisationFactor/3 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c4 | utilisationFactor/4 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c5 | utilisationFactor/5 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c6 | utilisationFactor/6 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c7 | utilisationFactor/7 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c8 | utilisationFactor/8 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c9 | utilisationFactor/9 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c10 | utilisationFactor/10 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c11 | utilisationFactor/11 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c12 | utilisationFactor/12 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c13 | utilisationFactor/13 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c14 | utilisationFactor/14 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c15 | utilisationFactor/15 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c16 | utilisationFactor/16 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c17 | utilisationFactor/17 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c18 | utilisationFactor/18 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c19 | utilisationFactor/19 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c20 | utilisationFactor/20 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c21 | utilisationFactor/21 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c22 | utilisationFactor/22 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c23 | utilisationFactor/23 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c24 | utilisationFactor/24 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c25 | utilisationFactor/25 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c26 | utilisationFactor/26 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c27 | utilisationFactor/27 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c28 | utilisationFactor/28 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c29 | utilisationFactor/29 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c30 | utilisationFactor/30 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c31 | utilisationFactor/31 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c32 | utilisationFactor/32 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c33 | utilisationFactor/33 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | eta-c34 | utilisationFactor/34 | EN ISO 13790 12.2.2 | etaCooling | 1e-9 |
      | qT-0 | monthsStandard/0 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-1 | monthsStandard/1 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-2 | monthsStandard/2 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-3 | monthsStandard/3 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-4 | monthsStandard/4 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-5 | monthsStandard/5 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-6 | monthsStandard/6 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-7 | monthsStandard/7 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-8 | monthsStandard/8 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-9 | monthsStandard/9 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-10 | monthsStandard/10 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qT-11 | monthsStandard/11 | DIN V 18599-2 monthly method | qT | 1e-9 |
      | qV-0 | monthsStandard/0 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-1 | monthsStandard/1 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-2 | monthsStandard/2 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-3 | monthsStandard/3 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-4 | monthsStandard/4 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-5 | monthsStandard/5 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-6 | monthsStandard/6 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-7 | monthsStandard/7 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-8 | monthsStandard/8 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-9 | monthsStandard/9 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-10 | monthsStandard/10 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qV-11 | monthsStandard/11 | DIN V 18599-2 monthly method | qV | 1e-9 |
      | qI-0 | monthsStandard/0 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-1 | monthsStandard/1 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-2 | monthsStandard/2 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-3 | monthsStandard/3 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-4 | monthsStandard/4 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-5 | monthsStandard/5 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-6 | monthsStandard/6 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-7 | monthsStandard/7 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-8 | monthsStandard/8 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-9 | monthsStandard/9 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-10 | monthsStandard/10 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | qI-11 | monthsStandard/11 | DIN V 18599-2 monthly method | qI | 1e-9 |
      | std-hT | standardMeta | DIN V 18599-2 monthly method | hT | 1e-9 |
      | std-hV | standardMeta | DIN V 18599-2 monthly method | hV | 1e-9 |
      | std-tau | standardMeta | DIN V 18599-2 monthly method | tauH | 1e-9 |
      | std-a | standardMeta | DIN V 18599-2 monthly method | a | 1e-9 |
      | heavy-tau | heavyMeta | DIN V 18599-2 monthly method | tauH | 1e-9 |
      | heavy-a | heavyMeta | DIN V 18599-2 monthly method | a | 1e-9 |
      | custom-tau | customMeta | DIN V 18599-2 monthly method | tauH | 1e-9 |
      | custom-a | customMeta | DIN V 18599-2 monthly method | a | 1e-9 |
      | zero0 | zeroGain | DIN V 18599-2 monthly method | qH.0 | 1e-9 |
      | zero1 | zeroGain | DIN V 18599-2 monthly method | qH.1 | 1e-9 |
      | zero2 | zeroGain | DIN V 18599-2 monthly method | qH.2 | 1e-9 |
      | zero3 | zeroGain | DIN V 18599-2 monthly method | qH.3 | 1e-9 |
      | zero4 | zeroGain | DIN V 18599-2 monthly method | qH.4 | 1e-9 |
      | zero5 | zeroGain | DIN V 18599-2 monthly method | qH.5 | 1e-9 |
      | zero6 | zeroGain | DIN V 18599-2 monthly method | qH.6 | 1e-9 |
      | zero7 | zeroGain | DIN V 18599-2 monthly method | qH.7 | 1e-9 |
      | zero8 | zeroGain | DIN V 18599-2 monthly method | qH.8 | 1e-9 |
      | zero9 | zeroGain | DIN V 18599-2 monthly method | qH.9 | 1e-9 |
      | zero10 | zeroGain | DIN V 18599-2 monthly method | qH.10 | 1e-9 |
      | zero11 | zeroGain | DIN V 18599-2 monthly method | qH.11 | 1e-9 |
      | cap0 | heatCapacity/0 | DIN V 18599-2 Table | capacityWhK | 1e-12 |
      | cap1 | heatCapacity/1 | DIN V 18599-2 Table | capacityWhK | 1e-12 |
      | cap2 | heatCapacity/2 | DIN V 18599-2 Table | capacityWhK | 1e-12 |
      | cap3 | heatCapacity/3 | DIN V 18599-2 Table | capacityWhK | 1e-12 |
