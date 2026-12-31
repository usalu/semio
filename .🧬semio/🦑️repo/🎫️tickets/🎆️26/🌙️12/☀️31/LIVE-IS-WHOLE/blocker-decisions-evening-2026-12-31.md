# ⚖️ Decisions on the 156 blockers open at 18:07, 31 December 2026

About 110 come from g1-m01, dated from 26 December on. Decided from the reports' text; what was checked on live, measured or compiled is said in the line. Long details were read up to 420 characters.

| Blocker | Decision | Priority | Ticket or duplicate of | Why, owner |
|---|---|---|---|---|
| g1-m01-230 | accepted | p1 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings, with remote-exec. A carried Rust test that finds no test counts as passed; the result must name the number of tests run. |
| g1-m01-46 | accepted | p1 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. The export does not end within 180 seconds and cannot be cancelled; first show the phase. |
| g1-m01-50 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. Measured in the report: wasm-opt held 2,958 MiB on a grant of 768 MiB. The step must book its size by the input before it starts. |
| g1-m01-66 | accepted | p1 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. A running build lost its source snapshot; who removed it is unknown. Every collector must respect a held snapshot and write down what it removes. |
| g1-m01-70 | accepted | p1 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. A saved archive makes the plugin crash when the editor is loaded anew. |
| g1-m01-72 | accepted | p1 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. A late cancel can tie an old document port; the guard must hold to the end. |
| g1-m15-700 | accepted | p1 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. A catalogue preparation of over 45 minutes held up a cargo call; whether it had stalled is not confirmed. |
| g1-m16-1238 | accepted | p1 | 26/09/05/BLOCK-PLUGIN-END-TO-END | Owner: the reporting ticket. Content laid down by an import has no owner when the import is cancelled; the new route stays off until then. |
| g1-m18-1329 | accepted | p1 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. Both missing crates are on live since 30 December, 17:38 (read). To be resolved when semio-hub-trinity has compiled; the job waits in the queue on g1-m21. |
| g1-server-3955 | accepted | p1 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. 52 texts are secured, 12 are to be looked for by the author on g1-m11. |
| g1-m01-110 | accepted | p2 | 26/12/23/NEST-PLUGIN-END-TO-END | Owner: the reporting ticket. A design task: undo of a linear result can exceed the size limit. |
| g1-m01-111 | accepted | p2 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. The page step reaches 1,665 owners of 1,000, 841 of them through Puzzle and 435 through Node Graph; its inputs must be narrowed. |
| g1-m01-133 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. Whoever ends a process must write down who, whom and why; today that is found out by guessing. |
| g1-m01-138 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. A Rust test was refused as changed while the same report counts all 397 files as unchanged. |
| g1-m01-141 | accepted | p2 | 26/12/23/NEST-PLUGIN-END-TO-END | Owner: the reporting ticket. A design task: a held command cannot keep its own copy of the captured frame. |
| g1-m01-142 | accepted | p2 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: the reporting ticket. A design task: The document knows only one mesh; the placement of parts needs a model of its own. |
| g1-m01-172 | accepted | p2 | 26/12/23/NEST-PLUGIN-END-TO-END | Owner: the reporting ticket. A design task: a running fill needs an acknowledged publication tied to its parent. |
| g1-m01-175 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. Sessions of another client, and sessions started by one, do not get the repo server. |
| g1-m01-183 | accepted | p2 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. Measured on live, 18:10: 4,064 of 4,000 lines, so over the limit. Split the crate. |
| g1-m01-188 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The pinned Rust toolchain is set up without rustfmt. |
| g1-m01-190 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. A Mac whose disk ignores upper and lower case cannot make the generated files, because the graph partition needs a case-sensitive one. |
| g1-m01-199 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. The claim query names no owner while it is still reading; it must say that it does not know yet. |
| g1-m01-226 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The pinned Python is not set up on that machine. |
| g1-m01-227 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. repo cache status ran 40 minutes and gave nothing; it needs a time limit and a partial answer. |
| g1-m01-41 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. Without a sealed graph partition no project query answers, and a fresh one does not end soon. |
| g1-m01-69 | accepted | p2 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. The browser test must use the contracts of the source it was built from. |
| g1-m01-90 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. A type check makes its own full snapshot while a build waits for the same one. |
| g1-m01-94 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. A check on the fleet is refused when the report on differing files is not read within 5 seconds. |
| g1-m01-96 | accepted | p2 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: the reporting ticket. A design task: Large archives have no proven saving and reopening in pages. |
| g1-m01-99 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. The graph worker reads its memory anew after each handover; 2,630 seconds went by before the first compile. |
| g1-m10-1106 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The shared store did not answer on g1-m10 at 17:01; whether it does now is not checked. |
| g1-m10-1110 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. The test rules have no runner for the node tests of the distribution. |
| g1-m10-1111 | accepted | p2 | 26/12/31/PREPARE-DRAW-FOR-PRODUCTION | Owner: Draw ticket. A design question: how a new release recognises tabs with unsaved work. |
| g1-m10-1112 | accepted | p2 | 26/12/31/PREPARE-DRAW-FOR-PRODUCTION | Owner: Draw ticket. The proof of origin reads thousands of records one by one. |
| g1-m15-697 | accepted | p2 | 26/11/26/GET-BIM-PLUGIN-WORKING-END-TO-END | Owner: BIM ticket. A design task: the section view needs the pick that the gesture holds. |
| g1-m15-699 | accepted | p2 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. repo format sends a Rust file to prettier; Rust belongs to rustfmt. |
| g1-m16-1237 | accepted | p2 | 26/09/05/BLOCK-PLUGIN-END-TO-END | Owner: the author on g1-m16. The limit is near in their unsent text (3,986 of 4,000 lines), not on live (measured 18:10). |
| g1-m18-1352 | accepted | p2 | 26/10/21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE | Owner: IFC ticket. Applying a held label stalls when a worker is opened again; the cause is not known. |
| g1-m21-790 | accepted | p2 | 26/12/30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN | Owner: acoustic ticket. A design task: the export must know the window's playback selection. |
| g1-server-3954 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets, who asked; the author on g1-m17 answers. |
| g1-m01-174 | accepted | p3 | 26/09/06/REMODEL-PLUGIN-END-TO-END | Owner: Remodel ticket. The documented command does not start by itself. |
| g1-m01-178 | accepted | p3 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The ticket command knows only a fixed list of clients and models. |
| g1-m01-204 | accepted | p3 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. A test in a snapshot may not load the hub's service worker. |
| g1-m01-209 | accepted | p3 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. Two writers of bun.lock give two different texts. |
| g1-m01-222 | accepted | p3 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. The tool list has no ssh client on macOS, and the worker names cannot be resolved there. |
| g1-m01-224 | accepted | p3 | 26/12/27/FAST-LANDINGS-AND-TESTS | Owner fast-landings. A path without ./ is refused; the message names the right form, so there is a way round. |
| g1-m01-236 | accepted | p3 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. The guide names a command that no longer exists. |
| g1-m01-52 | accepted | p3 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. Two plugin releases on one machine wait for one common lock. |
| g1-m03-631 | accepted | p3 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. A plain command must not need the free disk of a build. |
| g1-m03-632 | accepted | p3 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. A pinned tool that reads PDF text; a wish, nothing is stopped. |
| g1-m01-176 | deferred |  |  | Waits for the user: g1-m01 is closed for our jobs by their decision, so nobody of us frees its disk. Between 1 and 15 GiB were free in these reports; a build needs 13.5, a compiler image 24.5. The reports of the same kind are gathered here. |
| g1-m01-105 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the missing name describeHostHolderCommandV1 is no longer used anywhere below the repo modules. |
| g1-m01-106 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the missing name describeHostHolderCommandV1 is no longer used anywhere below the repo modules. |
| g1-m01-114 | resolved |  | 26/12/31/LIVE-IS-WHOLE | The fixture mobile-tabs.json is on live (read 18:08). The wish that a refusal names its owner is not followed up here. |
| g1-m01-116 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: step_prepare_envelope_owners is defined and called. |
| g1-m01-147 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Measured with repo limits on live, 31 December, 18:09: nothing near or over the limit. |
| g1-m01-180 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the Remodel workspace declares the capture crate, as member and as dependency. Its lock was accepted by Cargo this afternoon. |
| g1-m01-198 | resolved |  | 26/12/31/LIVE-IS-WHOLE | semio-framework-pack-json-canonical compiled as a library without an error on g1-m18, 31 December, between 16:37 and 17:05. Its tests were not run. |
| g1-m01-202 | resolved |  | 26/12/31/LIVE-IS-WHOLE | semio-framework-pack-json-canonical compiled as a library without an error on g1-m18, 31 December, between 16:37 and 17:05. Its tests were not run. |
| g1-m01-231 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the Remodel workspace declares the capture crate, as member and as dependency. Its lock was accepted by Cargo this afternoon. Who dropped the lines then is not known. |
| g1-m01-42 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the image export manifest declares the optional PDF crate. |
| g1-m01-81 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the structured module is there. |
| g1-m01-91 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the Forms site file is there. |
| g1-server-3950 | resolved |  | 26/12/31/LIVE-IS-WHOLE | Read on live, 31 December, 18:08; not compiled: the target the arrival named, member-ordinal.json, is there. |
| g1-server-3951 | resolved |  | 26/12/31/LIVE-IS-WHOLE | The folder has an emoji of its own on live since 31 December, 15:14:28. The catalogue still refuses about 74 other descriptors; that is another matter and lies with play. |
| g1-m01-100 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-101 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-102 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-103 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-104 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-107 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-109 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-112 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-113 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-115 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-117 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-118 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-120 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-121 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-122 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-124 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-125 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-132 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-134 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-135 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-136 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-137 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-139 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-140 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-145 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-146 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-171 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-173 | duplicate |  | g1-m01-175 | Same cause: the repo server is not registered in that client or session. |
| g1-m01-177 | duplicate |  | g1-m01-190 | Same cause: the graph partition needs a case-sensitive disk. |
| g1-m01-179 | duplicate |  | g1-m01-178 | Same cause: a fixed list in the ticket command. |
| g1-m01-184 | duplicate |  | g1-m21-778 | Same cause: prettier is registered but in no package file. |
| g1-m01-197 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-206 | duplicate |  | g1-m01-190 | Same cause: the graph partition needs a case-sensitive disk. |
| g1-m01-207 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-211 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-219 | duplicate |  | g1-m01-175 | Same cause: the repo server is not registered in that client or session. |
| g1-m01-220 | duplicate |  | g1-m01-175 | Same cause: the repo server is not registered in that client or session. |
| g1-m01-223 | duplicate |  | g1-m01-226 | Same cause: the pinned Python is missing. The wish for a disk query in the tool list is not followed up. |
| g1-m01-228 | duplicate |  | g1-m01-175 | Same cause: the repo server is not registered in that client or session. |
| g1-m01-242 | duplicate |  | g1-m01-227 | Same cause: a look at the cache has no time limit and no partial answer. |
| g1-m01-40 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-43 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-44 | duplicate |  | g1-m01-66 | Same kind: the source snapshot or a compiler file vanished during a running build; the cause was not confirmed there either. |
| g1-m01-45 | duplicate |  | g1-m01-41 | Same cause: the sealed graph partition is missing. |
| g1-m01-47 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-48 | duplicate |  | g1-m01-66 | Same kind: the source snapshot or a compiler file vanished during a running build; the cause was not confirmed there either. |
| g1-m01-49 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-51 | duplicate |  | g1-m01-41 | Same cause: the sealed graph partition is missing. |
| g1-m01-53 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-54 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-55 | duplicate |  | g1-m01-190 | Same cause: the graph partition needs a case-sensitive disk. |
| g1-m01-56 | duplicate |  | g1-m15-688 | Same cause: the booking does not fit what the step really needs, or what the machine can give. |
| g1-m01-57 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-59 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m01-61 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-62 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-63 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-65 | duplicate |  | g1-m01-66 | Same kind: the source snapshot or a compiler file vanished during a running build; the cause was not confirmed there either. |
| g1-m01-67 | duplicate |  | g1-m07-994 | Same cause: the compiler volume has a fixed size and cannot admit the next lane. |
| g1-m01-68 | duplicate |  | g1-m15-688 | Same cause: the booking does not fit what the step really needs, or what the machine can give. |
| g1-m01-80 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-85 | duplicate |  | g1-m15-688 | Same cause: the booking does not fit what the step really needs, or what the machine can give. |
| g1-m01-89 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-92 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m01-93 | duplicate |  | g1-m15-688 | Same cause: the booking does not fit what the step really needs, or what the machine can give. |
| g1-m01-95 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-97 | duplicate |  | g1-m01-176 | Same cause: too little free disk on g1-m01. |
| g1-m01-98 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m10-1109 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-695 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-696 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-701 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-702 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m15-703 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m16-1234 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m16-1235 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m16-1236 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m16-1239 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m16-1240 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1343 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1344 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m18-1349 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1350 | duplicate |  | g1-m18-1352 | The later report corrects this one: the same revision is not the cause. |
| g1-m21-787 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m21-788 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-789 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m21-791 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m21-792 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-793 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m21-794 | duplicate |  | g1-m15-688 | Same cause: the booking does not fit what the step really needs, or what the machine can give. |
| g1-m21-795 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |

## Second pass, 21:50

| Blocker | Decision | Priority | Ticket or duplicate of | Why, owner |
|---|---|---|---|---|
| g1-m18-1353 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-706 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1354 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-710 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-800 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-712 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-713 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1358 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m21-804 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m18-1359 | duplicate |  | g1-m18-1334 | Judged by the report's text: a light or focused job waits for memory on a busy machine. |
| g1-m15-705 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m15-709 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m21-802 | duplicate |  | g1-m21-777 | Judged by the report's text: a call waits and shows no reason to the caller. |
| g1-m18-1357 | duplicate |  | g1-m01-41 | Same cause: no sealed project graph is there, so no project query answers. |
| g1-m18-1355 | duplicate |  | g1-m18-1352 | Same kind: a panel worker stalls when it is opened again; the cause is not known. |
| g1-m15-707 | accepted | p2 | 26/09/06/ENERGY-PLUGIN-END-TO-END | Owner: energy ticket. The test build of the model editor is over the source limit; its black-box tests need crates of their own. |
| g1-m15-714 | accepted | p1 | 26/09/06/ENERGY-PLUGIN-END-TO-END | Owner: energy ticket. A design task: the check of a stored archive can be fooled by a marker inside the payload; it needs the typed reading of the whole archive. |
| g1-m21-803 | accepted | p2 | 26/12/30/ACOUSTIC-SPATIAL-SOUND-SIMULATION-PLUGIN | Owner: acoustic ticket. A design task: the STL import must take the file in pieces. |
| g1-m21-801 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. The proof of the compiler volume starts hdiutil and mount again and again; counted, its share of the time not measured. |
| g1-m18-1356 | accepted | p2 | 26/12/27/EVERY-WORKER-READY-AND-SELF-HEALING | Owner worker-readiness. A frozen source lacks a module it names (peaks), so a free Mac takes no native work. |
| g1-m10-1113 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets. A test was built from two different states of the shared source; the gate of change sets is the lasting answer. |
| g1-server-4033 | accepted | p2 | 26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE | Owner remote-exec. The installed native command knows an older schema than the server; it needs the next native release, whose publishing is the user's decision. |
| g1-server-4118 | accepted | p2 | 26/12/27/FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS | Owner lean-builds. An unchanged save rewrites the date of every file, so its own test is red on live; measured by the reporter. |
| g1-server-4137 | accepted | p2 | 26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE | Owner remote-exec. After a healed root list ten Macs withheld cargo until their next round; the probe should run again when a root Cargo.toml changes. |
| g1-server-4140 | accepted | p1 | 26/12/27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE | Owner remote-exec. A restored test program carries the folder of another lane; one test failed by it, found by the reporter, the matching code not read. |
| g1-server-4130 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets, who wrote it for the authors named; it is settled when they have answered. |
| g1-server-4131 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets, who wrote it for the authors named; it is settled when they have answered. |
| g1-server-4134 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets, who wrote it for the authors named; it is settled when they have answered. |
| g1-server-4136 | accepted | p2 | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Owner change-sets, who wrote it for the authors named; it is settled when they have answered. |
| g1-server-4138 | accepted | p3 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. A note to the author; settled when the list tool's mend has landed. |
| g1-server-4139 | accepted | p3 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. A note to the author; settled when the list tool's mend has landed. |
| g1-server-4123 | accepted | p3 | 26/12/31/LIVE-IS-WHOLE | Owner live-is-whole. A question to the owner of the architect plugin; nothing is broken by it. |
| g1-m21-805 | resolved |  | 26/12/31/LIVE-IS-WHOLE | The missing crate came to live on 31 December at 19:52 (raster, 📂️file/🥞️editable). Cargo accepted the hub over live at 21:14:01 with the list and lock that landed at 21:14:30. |
| g1-server-4127 | resolved |  | 26/12/27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE | Our mistake: the author's workspace line with nine levels is right. Withdrawn by change-sets; g1-server-4134 stands in its place. |
