import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const path="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📳️vibration/🦀️.rs";
const before=globalThis.powerTrowelPrefix?.get(path)??await readFile(path,"utf8");
const anchor="impl VibrationRegion {";
assert.equal(before.split(anchor).length,2);
const addition=`impl VibrationProgress {
    /// 📦️ Proves an axis-aligned coverage box lies in the most recently recorded influence cylinder.
    pub fn latest_covers_box(&self, bounds: [[f64; 3]; 2]) -> bool {
        let [lo, hi] = bounds;
        if !(0..3).all(|axis| lo[axis].is_finite() && hi[axis].is_finite() && lo[axis] <= hi[axis]) { return false; }
        [lo[0], hi[0]].into_iter().all(|x| [lo[1], hi[1]].into_iter().all(|y|
            [lo[2], hi[2]].into_iter().all(|z| self.latest.contains([x, y, z]))))
    }
}

`;
const tests=`
#[cfg(test)]
mod trowel_coverage_tests {
    use super::*;
    #[test]
    fn latest_recorded_cylinder_proves_the_entire_box() {
        let progress = VibrationProgress { passes: 2, dwell_seconds: 20.0, latest: VibrationRegion { top: [0.0,0.0,1.0], depth: 0.3, radius: 1.0, stock: [[-2.0,-2.0,0.0],[2.0,2.0,1.0]], duration_seconds: 10.0 } };
        assert!(progress.latest_covers_box([[-0.5,-0.5,0.8],[0.5,0.5,1.0]]));
        assert!(!progress.latest_covers_box([[-0.8,-0.8,0.8],[0.8,0.8,1.0]]));
        assert!(!progress.latest_covers_box([[-0.5,-0.5,0.6],[0.5,0.5,1.0]]));
        assert!(!progress.latest_covers_box([[f64::NAN,-0.5,0.8],[0.5,0.5,1.0]]));
        assert!(!progress.latest_covers_box([[0.5,-0.5,0.8],[-0.5,0.5,1.0]]));
    }
}
`;
const after=before.replace(anchor,addition+anchor)+tests;
assert(Buffer.byteLength(resolve(path))<=256);
const fmt=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});
assert.equal(fmt.exitCode,0,fmt.stderr.toString());
export const plannedEdits=[[path,before,after]];
console.log("Latest recorded vibration cylinder coverage proof staged; no earlier insertion is inferred.");
