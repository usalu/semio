# FEM dev servers on December 17

## Current verified preview

The [2D editor](http://127.0.0.1:6097/) and [3D editor](http://127.0.0.1:6098/) serve component `916549aa0f0f257af6c4a59851e5a895ee78e8b6be7a1c64dee92b9742e8f465`. Fresh Chromium tabs mounted both after correcting the selection port and SDK export. The current source candidate will use separate origins and needs matching component receipts before its browser suite runs. [Current authoring checkpoint](./fem-authoring-checkpoint-2026-12-17.md)

## Case-move and 3D authoring release

Candidate ports 6127 and 6128 now serve component `8ad4563f234077e1793a8a1fb26652bf750be37aa7393c8de1e73d01c986e475`. The build finished in 42 minutes 19 seconds and descriptor extraction took about 136 seconds. Both stable previews now serve this digest after the isolated candidates passed.

The candidate verification gates include 2D load selection through a case move, undo and redo, plus 3D face, nodal, member, solid pressure, solid thermal, point, member thermal, prescribed displacement, and node support authoring. Both dimensions separately exercise boot and re-solve. Both candidate reports matched the promoted digest. The 2D browser kept l5 selected in Dead, Live, Dead after Undo, and Live after Redo. The 3D browser created the point force, member thermal load, prescribed displacement, and node support. Candidate edit effects appeared after 319 ms in 2D and 420 ms in 3D. Both stable origins passed boot, node edit, and re-solve after promotion. The first visible edit took 505 ms in 2D and 209 ms in 3D. A separate 3D run authored the point force, member thermal load, prescribed displacement, and support in one document and verified fresh settled Dead Load results.

The subsequent build began at 07:35:36. Its isolated gates run on 6137 and 6138 and include window reset, 2D extra load and support forms, and 3D load selection through a case move. The authored real viewport face-pick feature still needs further mesher and mounted resource integration.

## Expanded inspector release

Both stable URLs now serve app-channel 26 component `b2af565d3d1ec2f37ad18987d50b381843190e12bf040d9a868944708f6f6705`. Open the [2D editor](http://127.0.0.1:6097/) or the [3D editor](http://127.0.0.1:6098/).

The component linked in 36 minutes and 2 seconds. Descriptor extraction took about 126 seconds. Isolated candidate origins 6117 and 6118 verified both receipt identities before promotion. The 2D probe created a nodal load in Live Load, a member load in Dead Load, and a region load in Live Load. The 3D probe created a face load in Dead Load and four loads in Live Load, covering a grounded node, a member, a solid pressure, and a solid temperature change. Both candidate pages booted, reflected a node edit, and solved again. First visible effects took 466 ms in 2D and 358 ms in 3D. After promotion both stable origins passed boot, node edit, and re-solve. The first page effect took 331 ms in 2D and 240 ms in 3D.

## Verified preview published at 06:15 local time

[2D editor](http://127.0.0.1:6097/) · [3D editor](http://127.0.0.1:6098/)

Both origins now serve channel-26 digest `4ccc432a1f8469da50273119fc86c46bf3be5a2344520cad72b36733681ef364`. The stage used a candidate origin per dimension before promotion. It verified exact owning cases for the new 2D node, member and area loads, and the 3D start-cap traction. The stable origins subsequently passed boot, node edit and re-solve. Separate candidate probes saved a 2D region mesh size of 1.5 m and a 3D solid mesh size of 0.8 m.

[Current authoring checkpoint and next build](./fem-authoring-checkpoint-2026-12-17.md)

## Earlier bring-up and verification


The local development servers serve the matched channel 26 FEM component at [FEM 2D](http://127.0.0.1:6097/) and [FEM 3D](http://127.0.0.1:6098/). Both stable routes returned HTTP 200 and published component SHA-256 `f324d47bcb38436cb684f0f390d4f3467648a393662023cf6dec60efb0d548a9`. The descriptor was extracted directly from that component with the rebuilt channel 26 descriptor tool.

Before promotion, the browser checks opened the Demo in both editors, edited a node's X coordinate, re-read the changed document, and observed solved results. The first visible edit effect took 341 ms in 2D and 423 ms in 3D under those runs. Both runs passed their 1,500 ms first-effect budget.

The initial servers returned healthy HTTP responses while their frontend and component spoke different channel versions. The matching rebuild also exposed invalid app notice declarations. The repairs aligned the dimension-qualified refusal codes with their mutation emissions and preserved one localized 3D solid value notice. The local browser staging command now uses the installed native transpiler without importing the managed host-capacity resolver.

The full FEM authoring audit remains open. See [the edge-load authoring check](./2d-edge-load-authoring.md), [native protocol verification](./retained-original-worker-ingress.md), and [development speed recommendations](./framework-development-feedback-2026-12-17.md).

The dedicated browser test on the stable 2D port also created a boundary edge load in Dead Load and verified both endpoint force pairs. The probe selected the exact edge through the Model canvas and used the Inspector dialog.

The stable 3D port separately passed a fresh browser boot and node edit with re-solve after promotion. Its first visible edit effect took 311 ms.

The native composition declaration test also passed after the page-ingress test adopted the public reactor entry from its owning crate. The new dependency only applies to tests.
