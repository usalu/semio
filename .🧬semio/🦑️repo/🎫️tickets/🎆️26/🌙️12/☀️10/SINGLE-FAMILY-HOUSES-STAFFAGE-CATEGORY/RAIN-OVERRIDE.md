# Daily rain override

Weather admits an optional 0–500 mm daily rain override. House weather resolves it before the calculated day; an explicit zero remains an override. The annual precipitation multiplier and daily climate used for phenology remain unchanged.

The address parameter is `rainmm`, the custom element attribute is `season-rainmm`, and the CLI flag is `--season-rain-mm`. House weather controls expose `data-quantity="rainMm"`, labelled “Daily rainfall” / “Tagesniederschlag”, with a reset to the calculated day. The custom element accepts `season-at="site"` for catalog houses and uses their authored site and committed climate normals. It prepares the same house context as React, retains lazy indexed volumes, and applies the civil sun and cloud lighting to its 3D stage.

Browser house scenes and headless exports both resolve exterior weather through `houseWeather`. Shared scenario and compilation verification is coordinated by the parent task.

The repository-managed test run `20261230T060300702Z-33500-krruvz` passed the weather, context, site, phenology and outlook adapters. The new differential case verifies that zero rainfall takes precedence over a wet normal and that 12 mm of rainfall wets a dry design day even when its yearly multiplier is zero. It checks address round-tripping, the schema bounds, the actual 1:50 export materials, and unchanged tree geometry. The Playwright scenario additionally checks damp and dry model stage states and resetting overrides by address. It still needs a current runnable site.

The focused `house-embed` feature passes via the repo-managed Bun adapter runner against SunCalc, including the authored-site parser, no attributes, rainy/dry scenes, day/night, and deferred indexed volume hydration.

The full focused adapter run `20261230T061317903Z-50169-12wwvd` passed 18 scenarios, including house embed, absolute daily rainfall, outlook rays and sky, site climate and roof context. The embed test runs the actual standalone preparation path with a SunCalc daylight oracle and checks preservation of lazy indexed model volumes. The staffage oracle registry now declares the three house embed, weather and outlook oracles. Ajv validated the entire registry in `20261230T061509594Z-88154-auuaf6` after the engine slugs were normalized.
