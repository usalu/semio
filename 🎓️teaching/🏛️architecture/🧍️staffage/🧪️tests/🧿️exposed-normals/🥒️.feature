@capability-staffage-exposed-normals
@oracle-trimesh-staffage-exposed-normals
@comparison-ordered-json-v1
Feature: The exposed area of a solid is judged with outward normals
  An inside-out closed solid, a loft with its caps off and a solid that touches another exactly give the area of the body that is really exposed, whatever the winding of their triangles, and `isClosed` is the kernel's closedness. THE REFERENCE is trimesh: it builds the cubes, the cylinder and the open loft skin itself, moves a probe out along its own face normal of each triangle and counts the triangle exposed when no other mesh contains the probe (ray parity).

  @id-inside-out-cube
  @level-quick
  @mode-differential
  Scenario: An inside-out closed cube half covered by an outward cube
    Given a unit cube wound inside out and a unit cube shifted by half its width
    When the exposed area of the first is measured
    Then it is five square metres

  @id-touching-cubes
  @level-quick
  @mode-differential
  Scenario: Two cubes touching exactly, one inside-out
    Given a unit cube wound inside out and an outward unit cube that shares one face
    When the exposed area of the first is measured
    Then it is five square metres

  @id-loft-on-cylinder
  @level-quick
  @mode-differential
  Scenario: An open loft skin lying exactly on a solid cylinder
    Given a tube of radius 0.1 and length 1 without caps and a solid cylinder of the same size
    When the exposed area of the tube is measured
    Then it is the whole lateral area

  @id-left-handed-loft
  @level-quick
  @mode-differential
  Scenario: An open loft skin in a left-handed frame
    Given the same tube and cylinder mirrored in x with a frame that says so
    When the exposed area of the tube is measured
    Then it is the whole lateral area

  @id-loft-in-box
  @level-quick
  @mode-differential
  Scenario: An open loft skin half inside a box
    Given the tube and a box that contains its lower half
    When the exposed area of the tube is measured
    Then it is half the lateral area

  @id-closedness
  @level-quick
  @mode-differential
  Scenario: Closedness
    Given a solid cylinder, a tube without caps and a tube with caps
    When closedness is asked
    Then the cylinder and the capped tube are closed and the open skin is not
