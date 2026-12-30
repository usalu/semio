# Draw worker client-notification isolation

A failure sending an advisory message to one browser client could prevent other tabs from receiving progress, offline readiness, or stale-release notices. It could also turn a successful cache fill into a failed installation or stop a stale worker from requesting an update. Advisory sends are now isolated per client, and a failure enumerating clients does not prevent verified files from being stored. Identical progress reports at a transfer’s last byte and its verification step are coalesced.

The service worker still requires each applicable tab to acknowledge preparation before activating an update. A tab that refuses that message leaves the update waiting and the requesting tab receives the refusal. This gate continues to protect unsaved work.

The language-neutral fixture simulates a client that throws on message delivery and an unavailable client enumeration. It exercises the real worker and downloader with verified bodies, checking successful install and offline fill, stale content triggering an update for the same scope, and blocked activation without every save acknowledgement. The original cases reproduced four failures. All 129 launcher and worker tests passed across 26 files (20261230T025328919Z-96260-8qnpxg). Controlled Vite staging and digest-pinned promotion verified the fixture’s installed bytes (20261230T025328913Z-96259-r8dtyd). Whether a particular browser throws merely because a tab closes was not tested.

The exact production native descriptor, Vite release and Chromium storage runs remain in host-memory admission. The current managed Vite output lacks a source witness, and the Pages checkout still contains the prior preview.
