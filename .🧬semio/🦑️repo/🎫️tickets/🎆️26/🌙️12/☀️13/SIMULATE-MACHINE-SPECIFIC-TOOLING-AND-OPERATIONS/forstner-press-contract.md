# Drill Press Forstner Bore

The installed Drill Press uses a generic pocket for the Forstner capability. The machine contract models a fixed vertical spindle, an outer rim that cuts a flat blind cylinder, and a center spur that cuts a pointed seat. The remaining web includes the point below the flat floor.

The operator selects the top face of a verified axis-aligned rectangular timber member. The stop depth, approach clearance, maximum quill stroke, bit projection below the chuck and radial edge web are explicit. Validate the selected member and the complete spindle sweep before persisting a step and again on saved replay. Refuse if the stroke exceeds machine travel, the chuck descends into the stock, the spur violates the remaining web, or another live member intersects an occupied sweep.

The modeled cutter volumes meet at the floor plane. A kernel implementation can overlap the spur base into the flat cylinder to avoid a coincident boundary. Its point remains at the modeled depth and the intersecting region is counted once. The preview should show the rim, center point and larger chuck at the depth stop. The neutral corpus covers a translated stock, stroke limits and fixtures at separate swept heights. The contract does not infer a material grade, heat or surface finish.
