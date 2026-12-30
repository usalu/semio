# Retirement trace recovery

The missing `🔌️PluginRuntime/🧺️handle-ui-intake/🔍️retirement-trace/🟦️.ts` was exclusively created from authenticated g1-m03 receipt `20261228T173108944Z-35783-zbn0fp`, SHA-256 `e314133f064772b78e253fa438ae2e7cb802bf6af99d645ed537115c0d4b4f37`, 757 bytes. Its peer barrel and guarded live barrel have the same SHA `9279cf65421b704bfde75bcbb219a233f342907fd3437e4d101fa03f64f9562d`. The module has no imports, exports the sole consumed function and admits all eight phase names used by the barrel. Other surveyed peers m15/m21/m06/m16/m01/m02/m10/m12/m14/m17/m20/m18 lacked the module; several carried different barrels. No candidate disagreement was found.

The neutral `retirement-trace-fixture.json` and `retirement-trace-check.ts` passed (`20261228T173206276Z-39052-ycxo7o`): default off, either explicit flag, exact mark name and identity/phase detail, 128-entry clearing, and storage failure containment. Ajv validated the fixture shape. No build occurred.

## Updated retirement event provider

The live intake SHA `0941df430187b1ae93cb731587d1232f400f2812b2fed98a3675f8118f934a81` and switch-plugin-app SHA `d9578f1ea267b7aff68523f5747bf48f371143b03e38ce810e353c0f079a31d2` now both import `markRetirementV1`, absent from the earlier recovered provider. Authenticated g1-m21 receipt `20261228T180144418Z-45003-29ykj5` has both exact caller hashes paired with provider SHA `8ddf4d41819e30068ea2afebae81c6f11899137445ab8c35923d79d28a8416ce`. Its shared recorder retains the original opt-in gates, per-name 128-mark cap and failure containment; it adds precisely `semio.instance.lifecycle.retired` and `semio.session.predecessor.retiring` marks with plugin and instance identity. The previous provider, both callers, and candidate were hash-guarded before replacing the provider with exact peer bytes. g1-m03 still held the earlier provider; m15/m06 lacked it.

The extended existing trace check failed before the change on missing `markRetirementV1` (`20261228T180210238Z-46830-4uvdpk`), then passed eight cases including both retirement names and original turn, opt-in and capacity checks (`20261228T180223922Z-47597-j3jukd`). No build was run.
