"""Where every new example lives inside the plugin."""

SUBSET = "🏅️standards/🔖️1/🪆️subsets/✳️any"
ARTIFACT = dict(bitmap="🖼️bitmap", grid2d="🔲️grid2d", wfc2d="◻️2d", grid3d="🧱️grid3d", wfc3d="🧊️3d")
FOLDER = {
    "brick-wall": "🧱️brick-wall", "city-skyline": "🌃️city-skyline", "celtic-knots": "🪢️celtic-knots",
    "circuit-board": "🔌️circuit-board", "castle-plan": "🏰️castle-plan", "rail-tracks": "🚂️rail-tracks",
    "town-houses": "🏘️town-houses", "rice-terraces": "🌾️rice-terraces", "hex-island": "🏝️hex-island", "walled-keep": "🏯️walled-keep",
}


def examples_dir(kind):
    return f"{ARTIFACT[kind]}/{SUBSET}/📚️examples"
