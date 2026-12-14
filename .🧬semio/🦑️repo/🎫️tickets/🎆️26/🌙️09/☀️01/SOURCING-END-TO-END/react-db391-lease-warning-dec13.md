# React db391 lease-order warning

The live owner logged a rank-6 component-model artifact request while a rank-7 shared compiler-writer image lease was held. The lease-order implementation classifies that as `outOfOrder`. Its authored default is `observe`: the observe path writes the `[lease-order]` diagnostic and continues, whereas `enforce` throws a typed `LeaseOrderErrorV1`. The actual log continued into component-model shared activity. Other rules, including hold-and-wait, self-deadlock, cycle and strict-wait, remain enforced under the authored policy; this warning does not guarantee their future success.

The same owner subsequently reported `925 unit(s), 4 component(s) staged, 41 stage run(s) ... 0 failure(s)` in 2,154 seconds. Its report `w5YMqqi/r/report.md` records exit 0 for all four component passes. It proceeded to the font-assets prerequisite. Thus this observed inversion did not fail the component driver. It is an order diagnostic about a real model artifact acquisition, not evidence that the required model publication is optional or safe to skip.

Browser readiness still depends on the later prepared activation, serving and authenticated source-keeper handshake; neither the warning nor the component report proves those gates or History acceptance. No owner, lease or build was changed during this read-only check.
