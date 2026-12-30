# Original unequal-endpoint sector specimens

The neutral vectors describe two distinct radius-2, height-3 closed sectors with the same arc endpoints A=(2,0,z) and B=(0,2,z): a +π/2 quarter and a −3π/2 three-quarter sector. Their arc midpoints are (√2,√2,z) and (−√2,−√2,z), respectively, and their analytic volumes are 3π and 9π. Each boundary contains five oriented face loops and nine named edges, every edge occurring once in each direction.

The independent Three.js oracle checks both endpoints and midpoints, polygon area times height against the analytic volumes, loop closure, and opposite coedge incidence. It passed in the Node REPL on 2026-12-30. These data do not establish face normal orientation, surface parameterization, seam pcurves, valid AP214/AP242 serialization, or native read_step acceptance. No STEP file or native regression was authored: doing so requires independently validating all STEP face bounds and periodic surface parameters, rather than relabeling these topology vectors as a valid solid. The available checked-in cylinder has coincident circle endpoints and is not an adequate replacement.

A repo-managed Python validator availability probe was canceled while waiting behind higher-priority release reservations. No native build or browser was run.
