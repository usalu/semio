# street-court-house: facts of the realistic model

A three-storey single-family house of 414 m² on a 9 x 20 m footprint on a narrow street plot: the top storey is shifted 4 m towards the street and cantilevers over the forecourt, the front door and the garage door on two storey-high bridge walls, behind a fully glazed front and a loggia. One facade covers all three storeys: light grey concrete with thick, irregular upright larch timbers cast into it. Every wall, floor and roof is an EPS core between two thin concrete skins that carry the load; the few windows of the bridge walls are placed for desk, tub, stair, bed and loggia chair, none near the support. The ground floor holds entrance, garage and an open living, dining and kitchen wing to the garden, the first floor four children's rooms and a family room, the top floor guest room, study and the parents' suite behind the glass front; one dog-leg stair between two cross walls joins them. The flat roof is a basketball half-court of 15 x 9 m fenced by seven equal sky-blue pipe arches (CHS 114.3) that spring plumb from the parapets, rise 4 m over the court and carry a safety net; a light steel stair with glass guards and sky-blue handrails climbs to it from the roof terrace behind the top storey, and a larch veranda one step above the lawn follows the garden front and turns to the dining room. Modelled with its plot, side path, forecourt and street edge, floor plans, sections and elevations at four scales.

## Materials (only these ids may be used)

skin (Outer skin, #c9c6bd), concrete (Inner skins and solid parts, #b9b7b0), eps (Expanded polystyrene EPS 150, #f3f3ee), larch (Larch, #c08a56), glass (Triple glazing 4-16-4-16-4, #9fc3cc), rail-glass (Laminated safety glass of railings, #b5d6d8), frame (Anthracite aluminium, #3a3f43), coping (Aluminium copings of the parapets, #a7abad), door (Front door, #b88a5b), door-white (Interior door leaves and frames, #f1efe9), screed (Floor finish 70 mm on the upper skin, #c9b694), plasterboard (Plasterboard partition on metal studs, #ebe8e1), court-surface (EPDM sports surface on drainage screed, #b5563f), line-paint (Line paint of the court markings, #ffffff), fitout (Joinery and furniture, #b88a5b), ceramic (Sanitary ware, #f7f7f4), pipe-steel (Steel pipe S355, #2271b3), steel (Galvanised steel, #8d9296), net (Knotless polyamide ball-stop and safety net, #2f3437), casing (Powder-coated steel casings of the heat pump and appliances, #6f767b), soil (Compacted subsoil, #8a7560), gravel (Gravel, #bdb5a4), lawn (Lawn on topsoil, #7f9f5a), paving (Concrete pavers, #c4c0b6), asphalt (Asphalt carriageway with kerb, #55585b)

## Pipes and cantilevers

[{"id": "court-pipes", "role": "court-fence", "colour": {"en": "sky blue", "de": "Himmelblau"}, "ral": "RAL 5015", "outerDiameterM": 0.1143}]
[{"id": "street-cantilever", "storey": "second-floor", "spanM": 4.0, "structure": "bridge-wall", "roof": "court"}]

## Bones, poses, clips

site, house, cantilever, court-fence, sliding-door
; poses self-weight, live-load, snow, wind, glazing-open; clips sun-and-shade, doors-open, load-ramp

## Openings to outside, in the plan frame of the layout (metres; sill and head above the storey floor)

### ground-floor: floor 0.15, height 2.7
- sliding-dining-south sliding dining/outside [-9.80,-3.70]-[-9.80,-0.70] sill 0 head 2.3
- sliding-living sliding living/outside [-9.80,0.70]-[-9.80,3.70] sill 0 head 2.3
- sliding-dining sliding dining/outside [-8.30,-4.30]-[-5.90,-4.30] sill 0 head 2.3
- window-kitchen window kitchen/outside [-3.50,-4.30]-[-1.10,-4.30] sill 1.1 head 2.3
- window-garage window garage/outside [6.45,-4.30]-[8.85,-4.30] sill 1.4 head 2.3
- window-living-1 window living/outside [-8.30,4.30]-[-5.90,4.30] sill 0.0 head 2.3
- window-living-2 window living/outside [-3.50,4.30]-[-1.10,4.30] sill 0.0 head 2.3
- window-wc window wc/outside [5.00,4.30]-[5.80,4.30] sill 1.4 head 2.3
- window-entrance window entrance/outside [6.70,4.30]-[9.10,4.30] sill 0.9 head 2.3
- door-garage-gate sliding garage/outside [9.80,-3.90]-[9.80,-1.30] sill 0 head 2.3
- door-entrance door entrance/outside [9.80,1.30]-[9.80,2.40] sill 0 head 2.3
- door-entrance-sidelight window entrance/outside [9.80,2.50]-[9.80,3.90] sill 0 head 2.3
- window-stair window stair/outside [0.85,4.30]-[1.65,4.30] sill 2.45 head 2.7
### first-floor: floor 3.25, height 2.7
- window-bedroom-1-south window bedroom-1/outside [-9.80,-3.70]-[-9.80,-0.70] sill 0.9 head 2.3
- window-bedroom-2-south window bedroom-2/outside [-9.80,0.70]-[-9.80,3.70] sill 0.9 head 2.3
- window-bedroom-1 window bedroom-1/outside [-8.30,-4.30]-[-5.90,-4.30] sill 0.9 head 2.3
- window-bath window bath/outside [-3.50,-4.30]-[-1.10,-4.30] sill 1.4 head 2.3
- window-laundry window laundry/outside [0.85,-4.30]-[1.65,-4.30] sill 1.4 head 2.3
- window-shower window shower/outside [3.90,-4.30]-[4.70,-4.30] sill 1.4 head 2.3
- window-family-east window family/outside [6.45,-4.30]-[8.85,-4.30] sill 0.9 head 2.3
- window-bedroom-2 window bedroom-2/outside [-8.30,4.30]-[-5.90,4.30] sill 0.9 head 2.3
- window-bedroom-3 window bedroom-3/outside [-3.50,4.30]-[-1.10,4.30] sill 0.9 head 2.3
- window-bedroom-4-1 window bedroom-4/outside [5.00,4.30]-[5.80,4.30] sill 1.4 head 2.3
- window-bedroom-4-2 window bedroom-4/outside [6.70,4.30]-[9.10,4.30] sill 0.9 head 2.3
- window-family-north window family/outside [9.80,-3.90]-[9.80,-1.30] sill 0.9 head 2.3
- window-bedroom-4-north window bedroom-4/outside [9.80,1.30]-[9.80,3.90] sill 0.9 head 2.3
- window-stair-2 window stair/outside [0.85,4.30]-[1.65,4.30] sill 0.0 head 1.15
- bridge-window-west-stair-2 window stair/outside [0.85,4.30]-[1.65,4.30] sill 2.45 head 2.7
### second-floor: floor 6.35, height 2.7
- door-terrace door hall/terrace [-5.80,-0.45]-[-5.80,0.45] sill 0 head 2.1
- door-guest-terrace door guest/terrace [-5.80,1.75]-[-5.80,2.65] sill 0 head 2.1
- glass-front-1 window main-bedroom/loggia [11.94,-4.10]-[11.94,-2.05] sill 0.0 head 2.7
- sliding-loggia sliding main-bedroom/loggia [11.94,-2.05]-[11.94,0.00] sill 0 head 2.7
- glass-front-3 window main-bedroom/loggia [11.94,0.00]-[11.94,2.05] sill 0.0 head 2.7
- glass-front-4 window main-bedroom/loggia [11.94,2.05]-[11.94,4.10] sill 0.0 head 2.7
- bridge-window-east-study window study/outside [-3.30,-4.30]-[-1.30,-4.30] sill 0.9 head 2.25
- bridge-window-east-shower window shower/outside [0.85,-4.30]-[1.65,-4.30] sill 1.35 head 2.25
- bridge-window-east-bath window bath/outside [3.45,-4.30]-[5.15,-4.30] sill 1.1 head 2.25
- bridge-window-east-main-bedroom window main-bedroom/outside [8.25,-4.30]-[8.85,-4.30] sill 0.9 head 1.5
- bridge-window-east-loggia window loggia/outside [12.40,-4.30]-[13.00,-4.30] sill 0.75 head 1.35
- bridge-window-west-guest window guest/outside [-3.30,4.30]-[-1.30,4.30] sill 0.9 head 2.25
- bridge-window-west-dressing window dressing/outside [5.00,4.30]-[5.80,4.30] sill 1.35 head 2.25
- bridge-window-west-main-bedroom window main-bedroom/outside [7.60,4.30]-[8.20,4.30] sill 1.1 head 1.7
- bridge-window-west-loggia window loggia/outside [12.40,4.30]-[13.00,4.30] sill 0.75 head 1.35
- bridge-window-west-stair window stair/outside [0.85,4.30]-[1.65,4.30] sill 0.0 head 1.15

## Solids 1:50: 713

## Solids 1:200: 172
