@capability-staffage-asset-validation
@oracle-numpy-staffage-asset-validation
@comparison-ordered-json-v1
Feature: Assets and the manifest are validated semantically
  Beyond the JSON Schema an asset must mean something: ids are unique, the rig is one tree with a single root, every reference resolves (shape bone, region and
  material; anchor bone; pose bones, contacts, thermal keys and loads; clip key poses, contact anchors, track targets; emitter anchors; structure supports;
  presentation defaults), there are at least 3 poses and 2 clips, key times ascend within the clip, every pose and key respects the joint limits, masses are
  not negative, emissivity lies in (0, 1], every physical parameter has a source, the elevation geometry is not empty, the nominal height is within 5 % and the
  width within 10 % of the evaluated default pose, phases and contact spans lie within the clip, planted looping clips advance as far as they plant, and every
  text has a non-empty English and German version. Every finding carries a path, a stable code and an English and German message.

  THE REFERENCE of the lateral ambiguity is numpy: it solves the bone chain with its full rest placement and maps the rest drawing to the pose. The python side applies the patches of the fixture with its own code. The semantic findings of the owned validator are stated by the subject as the codes the fixture names; the oracle restates the defects of the fixture from its own reading.

  @id-reference-walker-valid
  @level-quick
  @mode-differential
  Scenario: The reference walker is valid
    Given the reference walker asset
    When it is validated
    Then there are no issues

  @id-broken-variants
  @level-quick
  @mode-differential
  Scenario: A broken variant raises the matching code
    Given the reference walker with one defect of the fixture applied
    When it is validated
    Then the issues contain every expected code, none of the absent codes, and each issue has a path and an English and German message

  @id-manifest-agreement
  @level-quick
  @mode-differential
  Scenario: The manifest must agree with the assets
    Given the manifest of the fixture and its patched variants, among them an entry whose height differs by more than 5 percent
    When the manifest is validated against the assets
    Then the codes contain every expected code, and a manifest-mismatch issue is reported for the wrong height

  @id-lateral-findings
  @level-quick
  @mode-differential
  Scenario: A flat elevation shape is ambiguous only where neither the rest placement nor a solid places it
    Given the reference walker whose arm rests 12 degrees out of the paper and swings 25 degrees, the same arm without a 3D model at 1:50, an arm resting 90 degrees out and an arm spread 30 degrees in one pose
    When each is validated
    Then lateral-ambiguous is reported only for the bones, bands, tilts and paper errors of the fixture, with 0.04365 m beside the plane for a solid, 1.246 mm on paper at 1:50 without one and the reach limit at 90 degrees

  @id-lean-recomputed
  @level-quick
  @mode-differential
  Scenario: A third-party library recomputes the lean
    Given the arms of the vectors
    When numpy solves the chain with its rest placement and maps the rest drawing to the pose
    Then the tilt and the lean equal the validator's

  @id-large-drawing
  @level-quick
  @mode-differential
  Scenario: A drawing of millions of points is measured like a small one
    Given a plan outline of two million points
    When its extent is measured
    Then it is the extent numpy measures
