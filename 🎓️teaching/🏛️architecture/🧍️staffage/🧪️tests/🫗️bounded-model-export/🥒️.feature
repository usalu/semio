@capability-staffage-bounded-model-export
@no-oracle-staffage-bounded-model-export-own-law
@comparison-ordered-json-v1
Feature: The model export holds one asset and one query at a time
  A heavy asset (`sleeping-person`) kept the transport tracks of its last six poses and clips, 400 MB each, and was cancelled at 8192 MB while its first asset was written. A pass over many poses or assets must not keep anything of the previous ones.

  THE REFERENCE is the heap after a forced collection.

  @id-heap-across-poses
  @level-quick
  @mode-conformance
  Scenario: The heap does not grow from pose to pose
    Given `used-crt-television`, an asset with seven poses and a thermal emitter
    When the GLB of each pose is written one after the other and the heap is read after a forced collection
    Then the heap after the last pose is within 16 MB of the heap after the second

  @id-heap-across-assets
  @level-quick
  @mode-conformance
  Scenario: The heap does not grow from asset to asset
    Given five small assets of the catalog
    When the GLB of the first pose of each is written one after the other and the heap is read after a forced collection
    Then the heap after the last asset is within 16 MB of the heap after the second
