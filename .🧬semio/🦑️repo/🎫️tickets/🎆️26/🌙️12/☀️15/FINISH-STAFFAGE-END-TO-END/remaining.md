# Release checks for eleven staffage models

The release worker's `findingsOfText` validator ran on the realistic catalog document for each model with all checks enabled. The native cached Bun runtime ran the validator because the fleet was blocked. The table counts findings across the entire document.

| Model | Initial | Final | Main changes |
| --- | ---: | ---: | --- |
| used-tumble-dryer | 2 | 0 | Coarsened lifters and drum beads |
| used-microwave-oven | 2 | 0 | Restored the two rotary control bodies at 1:200 |
| used-forced-draught-oil-burner | 8 | 0 | Declared face sheets and widened thermal rings and hose caps |
| tilt-window | 2 | 0 | Redrew rails, jambs and plan at 1:500 and broadened stays |
| panel-radiator | 10 | 0 | Sized panels, grille, brackets, heat bands and joints |
| glass-balustrade | 2 | 0 | Simplified shoe section and rail in three views and widened shoe member |
| kneeling-gardener | 46 | 0 | Enlarged working details, thermal emitters and structural markers |
| mallard-duck | 38 | 0 | Removed overlapping feather root sections, thinned vanes and adjusted webs and structural markers |
| herring-gull | 36 | 0 | Modelled thin wing membranes and wider secondary vanes, adjusted structural markers |
| hedgehog | 23 | 0 | Resized facial features, plume and structural markers |
| domestic-cat | 50 | 0 | Assigned grouped thermal regions to head and paws and enlarged structural markers |

At coarse scales, the structural displays exaggerate the thickness of small bones and joints for visibility. These are schematic graphics. The material and mechanical inputs remain unchanged. This check covers the realistic documents. Styled renditions have their own validation pass.

## Realistic silhouette and printing follow-up

For the additional red squirrel and the seven revised drawings below, the final release worker returned no findings and the default print profile reported no violations. The measurements use the same `measureAsset` and `measureSuitability` calls as the ticket's `measure.ts`. The valve's front and plan outlines are fixed to the radiator because turning the round head does not translate its footprint. The gull elevation includes five grouped secondary vanes per wing. The gardener's kneeling pad is a filled strip in elevation and front view.

| Model | Scale | Elevation IoU | Front IoU | Plan IoU |
| --- | ---: | ---: | ---: | ---: |
| kneeling-gardener | 500 | 0.96163 | 0.98973 | 0.99206 |
| herring-gull | 500 | 0.99441 | 0.99752 | 0.99426 |
| red-squirrel | 500 | 0.95938 | 0.95722 | 0.95960 |
| glass-balustrade | 500 | 0.98902 | 0.97795 | 0.99590 |
| panel-radiator | 500 | 0.99963 | 0.99987 | 0.99985 |
| tilt-window | 500 | 1.00000 | 0.96223 | 1.00000 |
| used-forced-draught-oil-burner | 500 | 1.00000 | 1.00000 | 1.00000 |
| used-microwave-oven | 200 | 1.00000 | 0.98935 | 0.99798 |
