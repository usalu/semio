# Scroll focus helper recovery

Layout imported a missing shared scroll-focus module. The restored helper reveals the active descendant within the scrollport padded viewport, moves only that scrollport by the nearest required distance, resolves percentage padding against the viewport axis, accepts focusable SVG, and installs/removes a focus listener with the enabled React lifecycle. Band resize calls the same reveal function.

Four neutral geometry cases passed AJV and the independent SQLite oracle (20261228T070634993Z-63047-gf0gny). Six focused React DOM cases passed including the enabled lifecycle, percentage padding and focused SVG (20261228T070744398Z-66268-r4wcco). The first test run failed due to the repository test wrapper not exposing getByTestId; the harness was corrected before the green run. No native compiler was run.
