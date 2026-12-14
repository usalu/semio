# Ground Cellar Door History

Both SHA-pinned IFC captures agree. Authored rank 9 o-g-cellar-door uses straight wall w-g-cross, wall ordinal 12, IFC wall #722 and placement #714; usage #723 references layer set #291, AXIS2 NEGATIVE offset .1025. Source type is wt-int-205.

After prior bay fill #1146, #1147 is point (2.7,5,0), #1148 axis3 using up #522 and existing +X direction #973, #1149 local placement under #714. New rectangle #1150 (.9,.205) reuses #929; new extrusion #1151 uses #2 and #522 at depth 2.1, followed by representation #1152, definition #1153, opening #1154 and void relation #1155 to #722.

Fill placement #1156 reuses #937. Outer frame curve #1159 reuses points #939/#940 and adds top #1157/#1158; inner #1162 reuses #944/#945 and adds top #1160/#1161. New profile #1163 and solid #1164 reuse datum #951 at depth .08. Leaf center #1165=(0,1.05), axis2 #1166, rectangle #1167=.76×1.96 and solid #1168 reuse #957 at depth .04. Representation #1169 contains both solids, definition #1170 belongs to door #1171 (2.1×.9, SINGLE_SWING_LEFT), and #1172 fills opening #1154.

Authored dr-int-90 is timber and 2.1 high; first dr-cellar is steel and 2.0 high. Both share .9 width, left swing and .07/.08 frame. Later o-g-entry is 1×2.15, right swing and has opposite facing, so the first door’s orientation and size do not generalize. No build was run.
