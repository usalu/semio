# Site drawings and model review

## Reproduction

The later [outlook review](context-outlooks.md) adds an eye-level mode and a fourth optional scale field. Use ordinary `repo tools exec bun --` admission for any model rendering.

The retained `context-preview.ts` takes arguments such as `twin-cantilever/7`, `garden-veranda/7/model` and `street-court/1/parcel`. Run the script from the repository root with `repo tools exec bun --` and its ticket-relative path. The default uses native 1:500 site-plan SVG with light-solid paper and English annotation, rasterized through Sharp. The model path builds a 1:200 realistic body with surroundings, resolves the native scene and fits its axonometric view into a 960 × 720 software framebuffer. The parcel path omits the surrounding study. Site lighting uses 13:00 local time on the 21st in 2028. January explicitly exercises a lying snow treatment. These controlled review conditions do not reconstruct historical weather.

## Findings and changes

All eight site drawings were visually inspected. Roof notes crossing panels and dimensions or titles over the gardens were moved, with small paper masks behind selected spot levels. North and view indicators retain the original coordinate frame. The Office Laser checks passed in January and July for the 1:500 site plans and ordinary drawings, with 1:100 and 1:200 samples on Corner Football.

The model loader rejected repeated hyphens in mirrored visitor component IDs. The components now use named sides, and tests guard the slug grammar. All eight fitted 3D views then rendered. The review included winter Stacked Box, Street Court and Corner Football, and summer Courtyard Pool, Garden Veranda, Hillside Badminton, Slope Cantilever and Twin Cantilever. A solid skyline obscured the lake-facing view and the thick base of the extended terrain dominated the flatter parcels. A narrow trace now follows the sampled skyline and each terrain base follows the depth of its own section. The heath and garrigue planting is grouped with openings for the main view.

Courtyard Pool now has 46 roof modules distributed across three fields. Garden Veranda has 39 across both wings. Twin Cantilever has 16 across its upper roof and stair enclosure. Both lower paved roofs of Twin Cantilever have terrace doors and glazed guards and remain accessible. The narrow, partly covered Stacked Box middle gravel remnant was excluded. The 1:50 support and packing checks passed all eight houses. The updated counts, clearance measurements and test limitations are recorded in [the site model report](context-model.md).

The final landscape-only run passed 8 cases and 6,624 assertions. These are geometry studies with simplified vegetation and a diagrammatic skyline. The preview does not exercise browser compositing, all labels and languages, or every season and camera angle. The temporary PNGs belong under the ticket’s generated directory and were discarded after review.
