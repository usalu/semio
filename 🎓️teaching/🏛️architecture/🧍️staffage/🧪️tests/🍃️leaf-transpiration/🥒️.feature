@capability-staffage-leaf-transpiration
@oracle-coolprop-scipy-staffage-leaf-transpiration
@comparison-ordered-json-v1
Feature: Leaf transpiration with stomatal control
  A leaf balances absorbed sunlight against two-faced longwave exchange, convection and transpiration; transpiration is vapour transport through the stomata and the boundary layer in series (Penman-Monteith) and carries latent heat.

  THE REFERENCE is scipy brentq on the leaf energy balance with CoolProp saturation pressure and air properties, recomputed live by python. The subject states each verdict of the tolerances of the fixture (0.2 K, 3 percent, 2 W/m2) against the stored library values; the oracle states the same verdict from its own live solution against the stored values.

  @id-oracle-agreement
  @level-quick
  @mode-differential
  Scenario: Leaf temperature and fluxes match the oracle in every case
    Given a C3 leaf with maximum stomatal conductance 8 mm/s in full sun of 850 W/m2, air of 32 degrees Celsius at 35 percent humidity and wind of 1.5 m/s, and the shaded, night and windy cases
    When the thermal field is solved
    Then the leaf temperature matches the brentq oracle within 0.2 K and the fluxes within 3 percent

  @id-penman-monteith-closed-form
  @level-quick
  @mode-differential
  Scenario: The latent flux agrees with the Penman-Monteith closed form of the linearised balance
    Given every case where no dew forms
    When the latent flux is compared with the closed form
    Then it is within 15 percent plus 3 W/m2

  @id-energy-closure
  @level-quick
  @mode-differential
  Scenario: Absorbed sunlight equals radiation plus sensible plus latent heat
    Given every case
    When the balance of every leaf is closed
    Then the residual is zero to six decimals

  @id-vapour-flux
  @level-quick
  @mode-differential
  Scenario: Transpiration is a vapour flux and latent heat, distinct from convection
    Given the hot sunny dry case
    When the C3 leaf is read
    Then it transpires more than 100 g/m2/h, the latent heat equals the vapour flux times the latent heat of vaporisation and differs from the sensible heat by more than 20 W/m2

  @id-stomata-rules
  @level-quick
  @mode-differential
  Scenario: CAM stomata open at night, C3 stomata close in dry air and in the dark
    Given a CAM and a C3 leaf
    When the stomatal conductance is read in the dark, at 600 W/m2 and at two humidities
    Then CAM opens ten times wider at night, dry air and the dark close C3 and the conductance never exceeds the maximum

  @id-sun-shade-dry-humid
  @level-quick
  @mode-differential
  Scenario: A leaf transpires more in sun than in shade and more in dry than in humid air
    Given the hot sunny case in sun and in shade and at 20 and 80 percent humidity
    When the thermal field is solved
    Then sun and dry air raise the latent flux, sun raises the absorbed sunlight and hot dry air closes the stomata

  @id-dew
  @level-quick
  @mode-differential
  Scenario: Dew forms on a leaf colder than the dew point
    Given a CAM leaf in air of 15 degrees Celsius under a sky of minus 6 degrees Celsius
    When the thermal field is solved
    Then the stomata are open, the leaf is colder than the air and the latent and the moisture flux are negative
