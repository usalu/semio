@capability-vdi3805-1-cross-check
@oracle-vdi3805-1-cross-check
@comparison-numerical-v1
Feature: VDI 3805 radiator and valve laws reproduce the third-party cross-checks
  The independent oracle `🔮️oracles/🌐️cross-checks/🐍️.py` (scipy brentq for the operating point, the EN 442 logarithmic mean excess temperature, the IAPWS-95 water density table) writes the vectors in `shared://🔮️cross-checks/🔣️.json`; the Python adapter projects the blessed quantity of each vector and the Rust adapter evaluates the production radiator and valve laws on the same vector, so every row is compared by the feature's profile. A vector is named `<section>/<position>`.
  The nominal excess temperature is the exact logarithmic mean 49.8329 K and the valve law carries the water density, so no row is a known divergence.

  @id-clause-vector
  @level-quick
  @mode-differential
  Scenario Outline: the quantity <quantity> of the vector <vector> of <part> equals the independent oracle value
    Given the clause vector "<vector>" of "<part>"
    When the quantity "<quantity>" is evaluated
    Then it equals the independent oracle value within relative tolerance <tolerance>
    Examples:
      | id | vector | part | quantity | tolerance |
      | rad0 | radiators/0 | EN 442 | outputW | 1e-9 |
      | rad1 | radiators/1 | EN 442 | outputW | 1e-9 |
      | rad2 | radiators/2 | EN 442 | outputW | 1e-9 |
      | rad3 | radiators/3 | EN 442 | outputW | 1e-9 |
      | rad4 | radiators/4 | EN 442 | outputW | 1e-9 |
      | valve0 | valves/0 | VDI 3805 valve law | dropBar | 3e-5 |
      | valve1 | valves/1 | VDI 3805 valve law | dropBar | 3e-5 |
      | valve2 | valves/2 | VDI 3805 valve law | dropBar | 3e-5 |
      | valve3 | valves/3 | VDI 3805 valve law | dropBar | 3e-5 |
      | valve4 | valves/4 | VDI 3805 valve law | dropBar | 3e-5 |
