# World3d view-fit linkage

The WFC distribution linker reported a missing `🧱️instance-layers/🔲️drawn-scene/🟦️.ts` import from `🌐️World3dHost/🔍️view-fit/🎥️flight.tsx`. Ten reachable fleet peers lacked that path, including five with byte-identical flight caller, and no retained source cut or Git history contained it. The exact existing `worldDrawnScene` implementation already lives at `🌐️World3dHost/🎞️rig/🔲️drawn/🟦️.ts`, which the marquee and gumball use. Flight now imports that owner directly; no helper is duplicated. The existing rig tests compare a posed instance fit against Three.js `Box3`; both tests passed (20261227T073055556Z-6128-zxibbi).

Actual `linkDistributionEntry` on the WFC React entry now traversed 2306 modules with no World3d linkage complaint (20261227T073055625Z-6129-g1zo8y). It did not pass overall: it found unrelated missing exports `appCommandInvocation` in ShellHost window-invocation and `hostedContributionReceiversV1` in ShellHelpers contributions command, reported to the release owner. This is linkage evidence, not a browser or production build test.

Changed product path: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔍️view-fit/🎥️flight.tsx`. Retained ticket input `wfc-live-link.ts` reruns the same production linker.
