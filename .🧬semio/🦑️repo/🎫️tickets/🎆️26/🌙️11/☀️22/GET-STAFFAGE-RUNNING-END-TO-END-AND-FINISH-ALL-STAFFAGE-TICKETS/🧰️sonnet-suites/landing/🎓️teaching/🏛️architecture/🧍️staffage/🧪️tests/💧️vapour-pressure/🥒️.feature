@capability-staffage-vapour
@oracle-coolprop-staffage-vapour
@comparison-ordered-json-v1
Feature: Saturation vapour pressure
  The Buck (1996) Magnus form of the owned thermal physics reproduces IAPWS-95 water saturation pressure within 0.2 percent and converts relative humidity to vapour pressure and specific humidity.

  THE REFERENCE is CoolProp (IAPWS-95 saturation pressure, humid-air humidity ratio), cross-checked against psychrolib (ASHRAE Hyland-Wexler) within 0.3 percent; the python oracle writes the
  expected values of `🧫️fixtures/💧️vapour-pressure/🔣️.json` and states the deviation of the Magnus form itself.

  @id-saturation-iapws
  @level-quick
  @mode-differential
  Scenario: Saturation pressure against IAPWS-95
    Given the air temperatures of the fixture between 0.01 and 60 degrees Celsius, among them 0.01, 20, 37 and 60 degrees Celsius
    When the saturation vapour pressure is evaluated
    Then it deviates from the IAPWS-95 pressure by less than the relative tolerance of 0.2 percent, as 611.655, 2339.318, 6282.292 and 19946.43 Pa do

  @id-monotonic
  @level-quick
  @mode-differential
  Scenario: Saturation pressure rises strictly with temperature
    Given the temperatures from -20 to 60 degrees Celsius in steps of half a degree
    When the saturation vapour pressure is evaluated at each
    Then every pressure is greater than the one before

  @id-humidity-conversion
  @level-quick
  @mode-differential
  Scenario: Relative humidity becomes vapour pressure and specific humidity
    Given a relative humidity of 0.5 at 101325 Pa and the temperatures 5, 20 and 35 degrees Celsius
    When the ambient vapour pressure and the specific humidity are evaluated
    Then the vapour pressure is half of the IAPWS-95 saturation pressure within 0.2 percent and the specific humidity is that of humid air within 0.6 percent
