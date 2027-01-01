# Shared IFC exact source for the box and planar certificates

The current native preview used one source preparation per proof family. In R389, the two distinct AdvancedBrep requests used four full source passes through bounded parsing and exact coordinates. The baseline regression required two and observed four in `20270101T074204540Z-30661-4znicq`.

R390 binds one parsed IFC entity graph and one coordinate traversal to the exact source and request. The spline-box proof still requires authored real-number coordinate literals. The planar proof keeps its separate numeric admission rules. Both preserve their original source limits and use the same cancellation signal. The focused case now verifies concurrent spline-box and planar proofs from one source, observes two source passes, and rejects reuse for a different source or request.

The native tests passed nine cases and 21 assertions in `20270101T074419239Z-42112-21p5wf`, including retained coplanar support and WebIFC's independent mapping checks. Strict TypeScript passed the four-file application overlay in `20270101T074337955Z-39562-1i18fo`. The two independent builds emitted identical packages with ten assets totaling 7,070,685 bytes. Plan `23fcf98e8e4ba6116372ad49aecb563e8bf3d0077ce7f0ed595fe5dce692c631` in `20270101T074419237Z-42110-n7iq16`, build `20270101T074419245Z-42111-jy2p49`, package `1e4d10a8f63b148edf1ad84b67005982ae8cb15bd103b8eaf09922f3f65ba034` in `20270101T074514486Z-48984-3vr82x`.

Focused qualification exercises the retained native, Chromium and WebKit workflows in `20270101T074527422Z-50613-3fiv77`. [R389 local release](ifc-r389-coplanar-solid.md)

Focused qualification finished with 14 cases and 61 assertions. Exact ordinary source replay and the physical Chromium smoke passed under `20270101T074734972Z-77112-pfkbn3`, staging the package in the Pages checkout. The physical browser verified coplanar solids and indexed textures in two cases and 18 assertions. Source receipt `4cc64bc0dd5403c3653f6291bf049aba6bc29a86d9429d5330064a165742ae18`, Pages receipt `0bb6c621afdf922276c71dc4d1d44f6c643f82ad32eb6692f19e45d83b1c7eab`.

The staged browser aftercare passed twelve additional material and property authoring cases in `20270101T074811683Z-83424-tv66w2`. A thirteenth property-set history case was held by an inventory helper intended for a raw package directory. The physical-checkout adapter uses the pinned install manifest and the unchanged case then passed 30 assertions, including native undo and export, in `20270101T075538754Z-5896-215isw`.
