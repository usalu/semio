"""Select the managed browser build files carried unchanged into the Pages package."""

UNUSED = ('🖼️assets/🖼️images', '🖼️assets/🌱️metabolism', '🖼️assets/🗺️tile-proxy', '🖼️assets/🏚️abbau-aufbau', '🖼️assets/🏗️builder', '🖼️assets/📦️packages', '🖼️assets/🔍️resolver',
          '🖼️assets/🌐️published-page', '🔌️plugin-modules/🪺️nest/🧾️sources.json', '🔌️plugin-modules/🪺️nest/interfaces')
ENTRY_FILES = ('index.html', '404.html', '🌐️.html', '.semio-artifact.json', '🧾️packed.json')

def from_build(relative):
    return (
        relative not in ENTRY_FILES
        and not relative.endswith('.d.ts')
        and not any(relative == unused or relative.startswith(unused + '/') for unused in UNUSED)
    )

SHARED_ASSET_ROOTS = frozenset({
    "assets",
    "🧶️bundles",
    "🖼️assets",
    "renderer-modules",
    "🔌️plugin-modules/🪺️nest",
    "🔌️plugin-modules/🪞️vendor",
})
SHARED_TOP_LEVEL = frozenset(prefix.split("/", 1)[0] for prefix in SHARED_ASSET_ROOTS)


def shared_asset(name):
    return any(name.startswith(prefix + "/") for prefix in SHARED_ASSET_ROOTS)

