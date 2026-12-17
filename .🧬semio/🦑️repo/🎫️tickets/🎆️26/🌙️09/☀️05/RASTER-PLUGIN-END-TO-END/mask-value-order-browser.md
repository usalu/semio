# Mask Value Ordering in React

The mask slider renders a draft while the program publishes configuration. On React 6173, the public keyboard sequence raised the draft to 32. The trace recorded a setMaskValue request for 21, the Bucket interaction, the applied reply for 21, and only then submission of 32. The independently decoded mask stored alpha 21. Run 20261213T082347929Z-49132-5qhtly reproduced the failure. Earlier mask runs observed alpha 22 and 30 under the same interaction, and a separate run observed the requested value.

The slider now retains its directional dispatcher across rerenders of the same anchored control. The shell associates in-flight slider batches with the resolved program and document owner. A later action for that owner waits for previously pending measure batches before entering the input funnel. An action for a different owner can dispatch immediately. The shell captures and rechecks the owner when sending delayed actions and keeps batch metadata in the host.

A fresh React run presented a draft of 32 while the published slider and scene were still at 255. Bucket stored alpha 32 at the tested point (20261213T082714623Z-53645-2preu1). The mounted production hook test passed using simulated two-instance transport and real target resolution, and verified that the host-only marker stayed outside the funnel (20261213T082850096Z-57097-qfhuap). The existing 10 control tests passed after the stable lane change (20261213T082610470Z-52911-lsyxro). Full-alpha export, history and the final typecheck are running.

The current source and primary browser probe were read back from local recovery copies.

- `measure-dispatcher.ts 406e59134d86402485b395582658dc965891c4538fead96710cdd00d4290d77d`
- `measure-slider.tsx 96d97d4b5d33d21f588c5884b150ec274b0bb294adb8ec2eed6396c0e7b48b9a`
- `measure-shell-actions.ts 6e06605e5092996a2f8f5070486bfa12086dd8c224cf2efe43d62305c553a45f`
- `mask-order-browser.ts 815aeb4d91c6996fd47fa7727f6fb26d08319541a862332096d87d8cea1f5d4b`

The full follow-up passed in run 20261213T082855231Z-57181-bpl04d. At the interaction the rail showed 32 and its published value was 255. The trace recorded Bucket input at browser time 36,906.7 ms, entry of setMaskValue(32) at 37,032.3 ms, and entry of fillRegion at 37,706.4 ms. The decoded mask contained alpha 32 inside the intended 35 pixels and alpha 0 elsewhere. The full exported 512 × 512 alpha plane matched before and after Redo with SHA-256 `6754a51424162133ff7c3f3f3a70476dfa897d164099ab964ff4c64418f5bcb5`. Undo restored the original mask asset. The final combined mounted suite passed 5 tests in 2 files (20261213T082942549Z-60367-xtvncl).

The repository React TypeScript configuration reported zero diagnostics in the three changed files (20261213T083133103Z-62536-iibtx5). The broader queue requested a 4 GiB reservation while the managed Wasm build was active and had captured a pre-final revision; the verified focused run superseded it.

## Delayed action ownership

The Shell now verifies the captured input owner immediately after resolving the destination, before shell-owned transfer, history or other effects. The previous location allowed remote Undo and shell-controlled archive export to use a switched document. The actual input funnel with controlled effect ports reproduced both stale-owner cases before the change, then passed both and their same-owner controls (20261213T083550308Z-70169-1ypocu and 20261213T083635278Z-70716-uu7kbp). The existing cancellation suites passed 21 explicit-draft and 29 agent-artifact-route cases. The final four-file TypeScript check reported zero diagnostics in 20261213T083642660Z-70818-40bg9m. The additional changed file was read back from local recovery with SHA-256 `4ad82ca5adaa98ac9cf799932640b37ef900099b1959312cc00d64b636d872e6`.
