# iOS Shared Assets

The shared asset root is `🧰️framework/🔨️modules/🖼️assets`. Dashboard console references `🪧️logos/🛡️emblem/🌘️dark-round/🖋️vector.svg`; the matching native raster is `🪧️logos/🛡️emblem/🌘️dark-round/🖼️raster.png`.

Canonical font outlines are `🔤️fonts/🚀️anta/🏛️latin/📖️regular/🔤️outline.ttf` and `🔤️fonts/⌨️share-tech-mono/🏛️latin/📖️regular/🔤️outline.ttf`. Both share a basename, so copying both directly to the bundle root collides. Preserve distinct subdirectories via folder references or copy to distinct resource names during build; register the bundled font URLs via CoreText or list distinct bundle paths in UIAppFonts. Verify actual PostScript names from the font metadata before selecting SwiftUI custom fonts.

Fleet.xcodeproj currently has only a sources build phase, generated Info.plist, and no resources build phase. Add shared resource references and a PBXResourcesBuildPhase to the Fleet target; use paths relative to the project directory so checkout location is immaterial.
