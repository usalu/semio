# Mounted Opening Fuel Cap

The editor export contract declares MOUNTED_WORK_UNITS = 64 at export-model line 160, and editor unit test line 87 asserts the export contract uses it. The actual retained-command full-operation worker pump at lines 615–619 loans min(parent remaining fuel, contract.max_work_units_per_step) to session.pump_one_for_interactive_turn; the parent can leave less than 64, never more. Line 520 concerns rejected-session admission, not the normal pump.

First-opening axis work quote includes fixed 400 + 3*(64 + MAX_COEFFICIENT_BYTES) + 128 before host and point work, strictly greater than 64. Opening output nests the axis/placement/extrusion/shape checks; candidate first-door fill placement work quote at door-fill lines 43–44 nests first_opening_output_work_step. These unmodified turns cannot progress under the current mounted worker cap. The high-fuel standalone fixture does not establish mounted progress.

Use the editor mounted segmented-queue test seam near export-model tests line 1603 and the registration contract test, drive through the real pump at 64 initial fuel, and record actual remaining authority at the nested owner after outer work. Bounded retained comparison/replay cursors are needed unless the product contract is explicitly redesigned. No build was run.


## Current exact-cut recheck

In private cut 7e7c5ae5, `opening-axis::OpeningDirectionScan::locate_step` still requests `3 * (64 + MAX_COEFFICIENT_BYTES)` atomically before matching a direction. The opening point-three work quote begins at 200 before coefficient lengths, and the straight opening placement and shape work quotes nest additional fixed costs. The normal mounted loan is capped at 64; these calls cannot complete under that loan. The full original House carrier is not yet wired to normal mounted cold export, so this is a source-proven obstruction on reaching these branches, not evidence of an observed mounted House hang.

A complete bounded repair needs resumable source-bound direction row, component and decimal comparison state, plus incremental point/body replay validation and removal of whole-operation nested prequotes. It must preserve first-match order, graph identity, cancellation and retention. A separate component scanner can advance independently, but does not repair openings. A shared comparator can be reused only after proving the distinct source and graph custody contracts. No build or live source edit was performed.


## First-position source route

Exact private inventory 4bf33… already contains the real `step_original_first_door_point_issued` adapter: it binds opening ordinal 0, host wall 9 and final-wall 29 material, advances OriginalFlatOpeningCuts and OriginalIfcDoorOpeningProof, obtains the source-checked geometry anchor, and hands it to the same-read point writer. Root fixture lines 8524–8527 exercises denied, incremental and replay paths, but its one-item retained grant does not prove a 64-fuel turn. The lower point quote includes the host check plus 432 before owner-dependent replay work, so it cannot pass a 64-work loan.

Independent historical `verify-first-opening-history.py` plus its vectors passed both pinned captures and negative host, width and fill mutations (run 20261212T181822697Z-83431-fpm3kk). Separate point vectors verify anchor [3.6, 2, 0] (run 20261212T182106893Z-85762-toy29h). These are historical oracles, not an exact-cut Rust run. At 01:02 UTC Data free was 3,755,132 KiB, below the previously reported 14.5 GB admission floor; no safe current exact-cut compile route was established.


## Bounded axis source review

Exact private inventory 40197faedcbd145b969cbc1b130995b13a77b3ffe5130a0d52856c0566fed732 replaces the fixed large per-turn charge with retained credit, but opening-axis first_opening_axis64_step lines 370–378 still invokes direction_matches over the whole numeric payload after accumulating credit. OpeningDirectionScan similarly prepays a component then performs decimal preparation and comparison in one turn. Accumulated past work is not a bound on actual work and cancellation latency of that later operation. A sound repair stores the decimal comparison phase and byte/digit progress while retaining same graph and row identity.

The bounded anchor checks the host usage names the actual product and advances the source-bound IfcWallProductReceipt64 before lending host placement. IfcOwnedPointInput publication is followed by bounded receipt/order sealing before the point is exposed; receiver publication causes the owner to skip further payload scan. No concrete Rust signature error was identified in the scoped source review. No build or mounted fixture ran.


## Canonical decimal cursor prerequisite

The exact 40197 cut holds Part21F64Decimal in its Part21 values object. Its finite formatting buffer is 352 bytes and prepare uses synchronous fmt::write. Prepared text and parts are private; coefficient_len, matches_decimal and try_materialize are public whole-value operations. Part21Decimal has public negative, coefficient, scale and exponent fields. Exact comparison preserves sign, exponent and fraction scale and rejects appended coefficient zeros; negative zero is distinct. A shared bounded comparison needs immutable prepared field and indexed-byte access plus source-bound progress, and a separately justified bounded preparation step. Numeric equality or normalization would change the established canonical test contract. No live source change or build.


## Profile-axis exact-cut review

Private inventory 622e037544feb92f9f4ece1dfb1131179cc769755aae11da7ef8617acbf11554 advances typed point, axis and placement before source-bound dimensions and profile-axis admission. The bounded owner verifies the original earliest 2D origin and scans prior axis rows before donor admission. No concrete new Rust signature, visibility or publication-order issue was found in the scoped source review; no compilation or mounted fuel fixture ran. Legacy rectangle and extrusion paths still need their own bounded-work proof.

Independent existing IfcOpenShell oracle rerun 20261213T012456854Z-25597-7pkwwp passed both SHA-pinned captures, including wrong host, wrong rectangle width and foreign fill negatives. It checks rectangle #930 dimensions 0.9 by 0.25, extrusion depth 2, opening #934 and void #935. This is historical output evidence.


## First door fill and frame frontier

Independent IfcOpenShell run 20261213T013911903Z-38420-tsaf9b agrees in both captures: location #1 and up #926 are reused; direction #936 is (−1,0,0), axis #937 references #1/#926/#936, and placement #938 references #928/#937. Outer frame points #939–942 are (−.45,0), (.45,0), (.45,2), (−.45,2), with polyline #943. Inner points #944–947 are (−.38,.07), (.38,.07), (.38,1.93), (−.38,1.93), with polyline #948. Profile #949, frame solid #952, leaf #953–958, shape #959–960, door #961 and fill relation #962 follow.

Private inventory 71177f0d8272f88a739a60a386b93783df261faed95eb2e4fba2858cad081e74 still uses the legacy first_door_fill_placement_step and OriginalDoorFramePoint::step → first_door_frame_point_step. Their nested whole-operation quotes and 3*(64+MAX_COEFFICIENT_BYTES) charges prevent a 64-work route. A narrow next phase requires a same-source bounded fill-placement seal, then one source-derived frame corner through owned point scan and incremental receipt, preserving point reuse order and paid close. Historical vectors and real 64-work denial/replay/retirement are still needed; profile, leaf and shape remain further dependencies. No build.


## Door frame continuation

Exact private inventory 3bb6ed4bdbde1a278f51b7d01f1716ff3911a6d3371b777c04741b8bc66e1e12 has completed bounded outer and inner frame-loop adapters, but FrameProfile still calls the legacy prepare and receive path. Its work quote nests legacy fill placement and eight point receipts, and does not fit a 64-work mounted turn. Following historical profile #949, the required sequence is frame datum #950, axis #951, solid #952, leaf center #953, profile axis #954, rectangle #955, datum #956, axis #957 and solid #958, then shape and door/fill relation. Several legacy lower operations still request at least 64 plus the 352-byte coefficient maximum in one charge. Each needs source-bound bounded validation and publication, not just a bounded profile.

Existing historical IfcOpenShell oracle covers the fill and negative relationships. Exact staged typecheck and mounted 64-work tests for denial, replay, same-graph witness and retirement remain outstanding. No concrete new source signature or visibility issue was found in the scoped read. No safe local compile route was established from retained admission evidence, and no build ran.


## First completed Door and next frontier

Scoped source review of exact private inventory c898ab13e2061a701a6acddfd178671f1172acbaadef0bc778d56296344252dc found no definite new source, retention or 64-work replay defect in the final Door product and fills owner. This is not a typecheck or mounted execution.

The next authored opening is ordinal 1 o-b-light-n1 on Basement North. The historical continuation is point #963, axis #964, placement #965, rectangle/extrusion #966–967, shape #968–969, opening #970 and void #971. OriginalIfcOpeningFrontier, opening_point3_after_door_step, straight opening placement and body owners already describe the source-bound host and reused #929 profile axis, but their older whole-work paths have not thereby become 64-work compatible. The next bounded handoff must retain the completed Door #962 same-graph proof while advancing the frontier and reuse bounded point, axis, profile and void receipt machinery.


## Window void and table cut

Scoped source review of private f4ac06ac… found no definite new source-order, shape-admission, signature or one-item/64 startup failure in the first straight window void and table transitions. This is not a typecheck or proof of execution. The next window fill placement still contains atomic charges of 16 + 9*(64+352) and 3*(64+352); frame solid and glazing also retain charges above 64. They require bounded successors before full mounted progress. No new authenticated publisher or exact-current browser/Stdio artifact was established from existing evidence; same-cut warm rendered export remains conditional on actual publication and admission. No compile, browser, or new endpoint probe ran.
