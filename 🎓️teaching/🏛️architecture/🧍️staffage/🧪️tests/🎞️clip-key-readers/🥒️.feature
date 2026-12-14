@capability-staffage-clip-key-readers
@oracle-three-staffage-clip-keys
@comparison-ordered-json-v1
Feature: The keys of a clip read back by three and assimp reproduce every frame
  The reduced keys of a signal or of a clip are what the model JSON, the FBX and the GLB carry. three's keyframe interpolants evaluate the keys of the signals, and three's `FBXLoader` and assimp (`assimpjs`) read the FBX the owned
  writer wrote from the reduced keys of the sample-figure clips; interpolated at every original frame time, every frame is within the tolerance of its kind (1e-9 for translation, 1e-9 rad for a rotation, 1e-6 for a colour; the FBX tolerance
  of 2e-5 m and 2e-4 per quaternion component for the files).

  THE REFERENCES are three (`QuaternionKeyframeTrack` and `VectorKeyframeTrack` interpolants, `FBXLoader` and `AnimationMixer` tracks) and assimp (`assimpjs` reading the FBX channels, interpolated here by three's `Quaternion.slerp` and a straight line). The subject evaluates with the owned kernel.

  @id-signals-three
  @level-quick
  @mode-differential
  Scenario: Three's interpolants agree with the owned evaluation of the keys
    Given the signals and their reduced keys
    When three interpolates the keys at every original frame time
    Then every frame is within the tolerance of its kind

  @id-clip-fbx-three
  @level-quick
  @mode-differential
  Scenario: The FBX of a clip read by three reproduces every frame
    Given the clips of the sample figure written as FBX
    When three's FBXLoader reads the file and its interpolants are evaluated at every original frame time
    Then every node track is found and every frame is within the FBX tolerance

  @id-clip-fbx-assimp
  @level-quick
  @mode-differential
  Scenario: The FBX of a clip read by assimp reproduces every frame
    Given the clips of the sample figure written as FBX
    When assimp reads the file and its keys are interpolated at every original frame time
    Then every node track is found and every frame is within the FBX tolerance
