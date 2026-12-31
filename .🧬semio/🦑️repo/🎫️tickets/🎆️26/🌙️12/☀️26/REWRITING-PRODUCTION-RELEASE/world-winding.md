# World winding selection

Restored draw execution helpers to classify model orientation from the determinant of its column-major linear transform and select the corresponding pipeline for solid and shadow passes. A Rust unit test covers identity, reflection, double reflection and singular matrices; it has not yet been compiled. The equivalent formula was independently compared to Three.js for five translated and rotated transforms in `world-winding.test.ts` (1 test, 5 assertions passed; run 20261230T184422257Z-80606-9xmfoi). Pipeline resource construction is owned by the parallel worker.
