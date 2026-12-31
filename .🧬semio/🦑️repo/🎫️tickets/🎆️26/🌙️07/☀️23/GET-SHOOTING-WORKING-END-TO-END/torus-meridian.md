# Toroidal meridian sections

Coarse circumferential facets contract a mesh section toward the torus axis. The previous meridian matcher assumed uncontracted ellipse centers and rejected valid analytic sections at intermediate azimuths, leaving inaccurate faceted fills. Zero-offset meridians now use the existing offset-section algorithm, which checks contraction and samples the exact section.

The complete toroidal renderer test passes all 38 assertions, including scaled meridians and other cuts. The torus section fixture suite passes all 7 tests and 3335 assertions.
