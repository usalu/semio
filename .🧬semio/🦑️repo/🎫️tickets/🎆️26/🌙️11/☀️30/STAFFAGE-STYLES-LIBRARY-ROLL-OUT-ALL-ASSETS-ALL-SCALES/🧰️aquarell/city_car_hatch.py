"""🚗 Front projections of the city car's hinged tailgate and rear glazing."""
PANEL = {
    50: [(-.02, 0, .02, .60), (.05, 0, .045, .68), (.40, .005, .050, .70), (.70, 0, .045, .69), (.77, 0, .020, .62)],
    100: [(-.02, 0, .02, .60), (.05, 0, .045, .68), (.40, .005, .050, .70), (.70, 0, .045, .69), (.77, 0, .020, .62)],
    200: [(-.02, 0, .025, .60), (.40, .005, .050, .70), (.77, 0, .025, .62)],
    500: [(-.02, 0, .030, .60), (.40, .005, .055, .70), (.77, 0, .030, .62)],
}
GLASS_50 = [(.07, -.035, .003, .03), (.14, -.035, .026, .46), (.28, -.035, .035, .63), (.42, -.035, .026, .46), (.49, -.035, .003, .03)]


def front_hatch(scale, glazing=False):
    """🪟 Paint the hinged panel in its bone frame before projecting to the front."""
    stations = GLASS_50 if glazing else PANEL[scale]
    return {
        "id": "rear-glass" if glazing else "tailgate",
        "bone": "hatch", "role": "texture" if glazing else "body",
        "z": 2 if glazing else 1.9, "filled": True,
        "tone": .75 if glazing else .78, "swatch": "ultramarine-pale" if glazing else "alizarin-pale",
        "kind": "loft",
        "sections": [
            {"at": [u, v, 0], "rx": depth, "ry": width, "exponent": 2 if glazing else 4, "rotation": [.5, .5, .5, .5]}
            for u, v, depth, width in stations
        ],
    }
