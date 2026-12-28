@capability-staffage-model-split
@oracle-vite-staffage-model-split
@comparison-ordered-json-v1
Feature: The 3D code is split from the 2D path
  The release build puts the viewer, the stage, the volume module, the kernel (schema, tessellation, validation), the axonometric depiction and the GLB, FBX and bundle encoders into chunks of their own that the entry loads only on demand, and the entry carries none of them.

  THE REFERENCE is Rollup, run by Vite, over the real release configuration of the site: the side-effect flag Rollup records for every module it parses says which modules the configuration declares free of import-time side effects, and the chunk graph of the bundle (`imports` and `dynamicImports` of every chunk) says which chunks the entry loads statically. The owned classification and the owned text search must equal what Rollup recorded.

  @id-classification
  @level-long
  @mode-differential
  Scenario: Classification
    Then the volume module, the GLB, FBX, model and bundle exporters and the model kernel with its viewer are declared free of import-time side effects and nothing else is

  @id-release-build
  @level-long
  @mode-differential
  Scenario: Release build
    When the site is built in release mode
    Then the WebGL2 shaders, the GLB variants extension, the FBX header and the stage style are in lazy chunks and not in the entry chunk
    And the catalog manifest validator is in a lazy chunk and outside the entry's static import graph
