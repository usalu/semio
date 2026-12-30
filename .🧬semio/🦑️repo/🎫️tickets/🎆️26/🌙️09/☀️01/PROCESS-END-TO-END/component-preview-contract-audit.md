# Component preview contract verification

The live component-preview implementation exposes a staged sample contract: stage returns a bounded generator, canPresent checks ownership and geometry, and present commits the prepared geometry. The adjacent drag-preview suite already exercises this contract through presentComponentSample. The two older component-preview tests still called the removed update method and failed before reaching their geometry assertions.

The component-preview tests now use the existing staged-sample helper for translation, restoration and rotation. All existing assertions remain, including the independent Three.js world-rotation calculation and checks that shared geometry is unchanged and restored. No production geometry code was changed.

Before the edit, the two exact test files reported 9 pass and 2 fail, both due to the absent update method. After the edit, the same exact files passed 11/11 tests with 1,285 assertions. The broader 71-suite run was not repeated.
