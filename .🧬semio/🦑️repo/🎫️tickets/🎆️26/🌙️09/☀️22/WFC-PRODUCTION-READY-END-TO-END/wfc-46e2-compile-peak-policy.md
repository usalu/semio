# 46e2 measured compile peaks and enforcement

`native-wfc-site-dec29-direct-repaired.log:5686–5702` reports five completed unlisted library unit peaks against the 16g library budget of 1,536 MB: bitmap model 1,731 MB, bitmap editor 1,732 MB, Grid3D editor 1,808 MB, Grid3D viewer 1,807 MB and bitmap viewer 1,741 MB. These are measured performance findings, not proof that the final component linked.

In the exact held 46e2 source, `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🏔️ceiling/🧬️schema/🔣️.json:10` sets `enforcement` to `report`. The held `🧩️component-pass/🟦️.ts:676–683` logs completed-unit alarms, but appends them to `ceilingBreaches` only under `fail`; line 1707 throws only when that list is nonempty. Thus these alarms do not trigger this run's final completed-unit ceiling refusal. Live and held policy SHA-256 both `7ba134318f98ad1bf2bd8bd38cf687d0264e75a8c00ac3953a8f2f42a49c9f63`; component pass both `052944fa6ecfd3ccddde48feb7aeb396ffa5c22546f45f71205fe0f7e7ad4019` (`20261229T220416493Z-31096-h6fv5i`).

Separate runtime warden, memory-grant and cargo failure gates still apply: the same log records a capacity-growth timeout and the real Rust import error. The report policy does not excuse later `repo limits`/land policy or imply the five unit peaks are within budget. No policy, list, runtime or global threshold was edited; no compiler ran.
