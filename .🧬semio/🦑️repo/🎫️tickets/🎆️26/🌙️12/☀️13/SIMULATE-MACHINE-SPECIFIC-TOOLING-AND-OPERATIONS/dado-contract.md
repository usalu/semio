# Stacked Dado Cutter Contract

A stationary vertical dado stack cuts the underside of an aligned timber member carried across the table. The plane of motion is parallel to X and the spindle axle is parallel to Y. Cutter stack width equals the transverse groove width. At an exposure (d) below cutting radius (r), the spindle sits (r-d) beneath the table plane and the half-chord at the stock underside is (sqrt{d(2r-d)}). Feed must start and finish beyond the stock ends by that half-chord and stay within the installed travel, so the complete groove runs edge to edge. Interior stopped grooves need separate swept curved-end geometry.

The complete cut removes a rectangular underside groove whose floor is set by the blade exposure. Stock remains connected above the groove through the required web. Admit aligned certified timber, a fence setting fully inside both transverse edges, positive stack dimensions consistent with tool ratings, no nearby members in the swept envelope and stock supported on the table. Preview the actual circular stack at both ends and the cut-line envelope under the stock. For the complete feed, an exact orthogonal subtraction is equivalent to the resulting cavity. Replay must preserve workpiece identity and declared timber while dropping pristine stock certification.

The Three.js fixture models the cutter cross section and independently checks the approach chord, full-feed clearance and removed volume. The native recipe and editor admission are pending.


## Event and Editor Work

Use a typed Dado measure with blade radius, stack width, exposed depth, remaining web, rated feed travel, fence position and the actual start and end feed coordinates. Store the start and end in the assembly frame. The fixed table spindle runs along Y, stock feeds along X, and the groove opens on the underside. The workshop recipe binds the equipped cutter dimensions and rated travel. A catalogue row may estimate cut volume using the fitted groove; exact volume comes from the certified current blank and admitted feed.

Use selection to identify the live rectangular timber revision. A click on its top face sets the fence line and projects to the underside. Compute the full-spanned start and end from the selected blank and a positive approach allowance. Draw both circular cutter ends, the fence line and the resulting groove while the operation is armed. The path stored by the committed event is the same one visualized by the preview. Replay rechecks the stock certificate, continuous travel and clearance without reading mutable workshop parameters. It consumes one revision and emits one connected cut member.

Keep stationary plunge cuts and blind stopped grooves with their own machine geometry. Release the complete table feed only after a native test classifies the underside cavity, roof and sidewall, and an editor test confirms the cut follows the selected timber's lower face.
