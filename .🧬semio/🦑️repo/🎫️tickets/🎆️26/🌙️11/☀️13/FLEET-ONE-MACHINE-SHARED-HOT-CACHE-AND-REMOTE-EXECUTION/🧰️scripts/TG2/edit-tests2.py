from lib import edit
edit("📒️baseline/🧪️tests/🔬️typecheck/🟦️.ts",[
('test("a live type check that fails or names no complete result refuses the error as caused by the stage and is not cached"','test("a live type check that fails or names no complete result is measured once more and then leaves the gate unverified, never the error caused by the stage, and is not cached"'),
('expect(lost.gate.status).toBe("failed");expect(lost.text).toContain("no verdict on the live tree (the run failed: tsc lost)");','expect(lost.gate.status).toBe("unverified");expect(lost.gate.reason).toBe("baseline");expect(calls).toEqual(["lib/b.ts","lib/b.ts"]);expect(lost.text).toContain("the baseline of the live tree did not complete (the run failed: tsc lost): this is not a verdict on the change");expect(lost.text).not.toContain("caused by this stage");'),
('toEqual([["lib/b.ts","unknown",false]]);expect(existsSync(landBaselineLedgerPathV1(silent.root))).toBe(false);','toEqual([["lib/b.ts","unverified",false]]);expect(existsSync(landBaselineLedgerPathV1(silent.root))).toBe(false);'),
])
