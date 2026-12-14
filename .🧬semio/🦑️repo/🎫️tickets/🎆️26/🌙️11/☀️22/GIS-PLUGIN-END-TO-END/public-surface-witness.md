# Map Public Surface Witness

The Artifact panel renders virtualized feature rows under positions, routes, and regions, keyed and labeled by raw feature ID. Its tree root owns the interaction selection binding; the layer rows retain visibility actions. The selected feature is shown in Inspection with ID and kind only. The focusFeature command frames the camera and neither selects the feature nor exposes payload fields.

MapFeature stores its full payload as DslValue data. A minted position payload has label, lon, and lat properties; the tests read these directly using data.get. A deterministic readable witness can extend the Inspection selected-position section with localized Label, Longitude, and Latitude rows and stable IDs (e.g. gis2d-play-inspector.feature.label, .longitude, .latitude), preserving existing Artifact tree selection and visibility controls. Render from the selected position in the actual document snapshot, and omit unavailable or malformed values. This provides a user-visible value witness without depending on React internals or clipped History labels.

Sources: gismap editor panels artifact/🦀️.rs and inspection/🦀️.rs; editor commands view/🦀️.rs and features/🦀️.rs; schema feature/🦀️.rs.
