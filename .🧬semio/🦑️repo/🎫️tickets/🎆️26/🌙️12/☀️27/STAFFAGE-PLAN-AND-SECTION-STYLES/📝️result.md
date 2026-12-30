# Playground plan and section styles

Scene settings expose authored styles in plan, section and the 3D model. Styles remain selected across tabs. Application is conditional on the asset, view and scale. The renderer requests only the chosen rendition for each distinct placed asset, with at most four requests in progress, and lets the user cancel those requests.

The canvas and composition exports use the authored rendition. A regression test compares realistic and Goofy Walking Commuter renderings, checks that the selected rendition is the only one requested, validates the namespaced SVG and compares the composed PDF output. Chromium and WebKit exercised this style through the staged release at 390 × 844.
