@capability-staffage-representation
@oracle-shapely-staffage-geometry
@comparison-ordered-json-v1
Feature: A silhouette gate names the worst point
  The gate of a volume against a drawing reports a boundary distance; the worst point says where: the point of one outline farthest from the other outline, with its distance and the side that has it.

  THE REFERENCE is shapely: it densifies both outlines and takes the point of either with the largest distance to the other.

  @id-worst-point-of-a-fin-and-a-notch
  @level-quick
  @mode-differential
  Scenario: A fin of the body and a notch in the body are found
    Given a rectangular drawing and a body with a pointed fin, and another body with a notch
    When the worst point of each comparison is searched
    Then its coordinates to one decimal, its distance to two decimals and its side equal those of shapely
