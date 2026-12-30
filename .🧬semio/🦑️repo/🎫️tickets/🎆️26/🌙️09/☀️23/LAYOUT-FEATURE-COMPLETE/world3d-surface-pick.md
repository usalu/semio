# World3d surface pick

Restored the missing surface owner by extracting the existing drawn-instance ray/triangle traversal. The engagement caller receives the nearest world-space point; ordinary click selection uses the same traversal to obtain its instance ID. The existing per-instance transform, disabled behavior and section clipping are unchanged.

A neutral fixture compares nearest, clipped, disabled, missed and transformed picks with Three.js intersection. The existing independent viewport selection sweep also passes; together the suites passed 808 assertions (run 20261226T191825785Z-10812-7wsq30). Vite/browser integration remains to be checked.
