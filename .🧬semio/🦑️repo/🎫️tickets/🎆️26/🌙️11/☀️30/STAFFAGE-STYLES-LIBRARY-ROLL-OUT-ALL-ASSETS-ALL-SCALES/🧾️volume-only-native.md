# Exact-scale native models without drawings

The native `modelOf` path accepted the selected volumes from the live catalog at the exact requested scale. Each case had an unavailable Realistic drawing and no styled drawing entry at that scale. The model contained the expected body solids and one default pose.

| Asset | Style | Scale | Styled solids |
|---|---|---:|---:|
| Domestic cat | Manga | 1:500 | 23 |
| Domestic cat | Futuristic | 1:500 | 24 |
| Kneeling gardener | Futuristic | 1:200 | 26 |
| Kneeling gardener | Retro | 1:500 | 24 |

The native volume model uses the authored body at the requested scale. The standard contact-sheet command needs an eligible 2D drawing for the silhouette overlays. The style-specific volume reviews use posed meshes for the volume-only cases.
