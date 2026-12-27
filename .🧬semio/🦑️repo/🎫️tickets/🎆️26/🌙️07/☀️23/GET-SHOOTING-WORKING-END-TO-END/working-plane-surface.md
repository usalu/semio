# Working-plane surface module

Restored the missing surface module imported by the World3dHost bridge. The implementation preserves the prior HEAD triangle intersection, instance transform, fallback position, nearest hit, indexed mesh and section clipping behavior. The extracted raycast returns its selected instance and distance.

The focused test initially failed with the missing import; after restoration, two tests and 13 assertions pass. Neutral triangle vectors agree with Three.js Ray.intersectTriangle, and the tests cover transforms and clipping. The full React integration is owned by the coordinating worker and was not rerun here.
