@capability-staffage-habitat-places
@oracle-scipy-staffage-habitat-places
@comparison-ordered-json-v1
Feature: The verdict of a place matches where the plants really grow
  Every plant is judged at stations where a source shows that it grows in the open ground for decades, at the edges of its range, and where a source shows that it cannot grow.
  Each row of the fixture cites the page that shows it; a place where the plant grows is native or thrives, an edge of its range may be marginal, a place where it fails is unsuitable or only for shelter.

  THE REFERENCE recomputes the daily temperature with scipy's periodic cubic spline, the daily rain with PCHIP, the yearly figures with numpy and the native regions with shapely (🐍️.py).

  @id-places
  @level-quick
  @mode-differential
  Scenario: Every plant where it grows and where it cannot
    Given the rows of observed places of every habitat file
    When each place is judged under its normal weather, watered where the planting is irrigated
    Then every verdict lies in the set of its row and equals the one of the reference

  @id-coverage
  @level-quick
  @mode-differential
  Scenario: The rows cover every plant
    Given the rows and references of the fixture
    Then every plant has at least four places where it grows and three where it fails, and every row names a known station and a cited page
