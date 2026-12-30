# Species-specific garden tree review

## Design

The six tree species shared an identical five-lobed crown across 32 planted trees on eight parcels. A dormant tree appeared as an uninterrupted brown canopy on the plan. The revised parcel model gives each species its own proportions, bark, branch rise, clear stem and lateral spread. Field maple has a rounded five-limb crown. The three oak forms have six main limbs with different trunk sizes, lower branching heights and spread. Rowan has four upright branching groups. The birch has a pale, finer trunk with five drooping branch tips. These are authored architectural proportions for maintained garden trees. The existing managed height and spread limits remain in use.

Each permanent trunk supports tapered scaffold limbs, tips and lateral branches. The 3D leaf volumes use the season signal. The site drawing samples 28 rays from the trunk, taking the outermost intersection with the horizontal projection of the leaf ellipsoids. A bare plan symbol shows the projected branches and trunk location. The same geometry feeds ordinary elevations. The off-parcel landscape keeps its simpler tree forms.

## Verification

The initial Corner Football case failed at the missing branch tip before implementation. The language-neutral house context fixture now supplies six expected branch counts and tip directions. The permanent house context test uses Three.js to check plan perimeter points against the projected circles. The subject and oracle were invoked directly and matched for all eight sites and the four fixture months. The additional ticket test checks endpoint continuity and stable branches through winter. Both ticket suites `context.test.ts` and `context-trees.test.ts` passed together with 42 cases and 5,125 assertions, including the native Office Laser print checks. The scoped strict TypeScript check reported no diagnostics in the house context code and permanent test adapter.

Native SVG inspection at 1:500 showed that Street Court in January needed lateral forks to distinguish the leafless rowan symbol. Garden Veranda in July needed the lower lawn spot level moved 2 m left to avoid marking a tree. Both corrections were inspected on the regenerated plans and the temporary PNGs were removed. This pass tested 3D geometry numerically and reviewed two plans. It did not repeat the earlier eight-house software renderer run, inspect browser shading or certify the horticultural dimensions.
