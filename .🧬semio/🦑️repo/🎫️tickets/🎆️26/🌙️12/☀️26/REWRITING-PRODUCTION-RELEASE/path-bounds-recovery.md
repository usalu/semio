# Path bounds recovery

The Canvas2dHost painter imports includePathExtremaV1 from a missing path bounds module. Authenticated peer g1-m21 provided the self-contained implementation (SHA-256 854cbc63bbe7129690af2af19e82170edf78fbd50cace15ef7659fc07e026b84), restored without alteration. Peer g1-m15 lacked it; g1-m02 had an older different implementation.

Neutral quadratic, cubic and arc fixtures passed against independent Three.js sampled curve bounds under affine transforms (repo run 20261230T163731527Z-74037-gybznn). The package-specific typecheck was submitted; broader production verification is coordinated by the release owner.
