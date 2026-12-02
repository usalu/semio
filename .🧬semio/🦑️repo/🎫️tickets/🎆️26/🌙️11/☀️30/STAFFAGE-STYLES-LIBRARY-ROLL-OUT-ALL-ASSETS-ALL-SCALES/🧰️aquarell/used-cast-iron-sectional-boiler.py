"""🎨 Cast iron boiler with blanked burner door."""
from garden import draw

PALETTE = {
    "foot": ("softwood", "yellow-ochre-pale", .8),
    "coat": ("painted-steel", "sap-green-pale", .8),
    "iron": ("cast-iron", "neutral-tint", .8),
    "steel": ("steel", "shadow-blue", .8),
    "flue": ("flue-steel", "graphite", .8),
}


def scale50(p):
    p.cloud("sleeper-minus-0p22", "bearers", "foot", 1, (0.48, 0, -0.22, 0.5, 0.05, 16), (0.48, 0.1, -0.22, 0.5, 0.05, 16))
    p.cloud("sleeper-0p22", "bearers", "foot", 1, (0.48, 0, 0.22, 0.5, 0.05, 16), (0.48, 0.1, 0.22, 0.5, 0.05, 16))
    p.cloud("channels", "boiler", "steel", 2, (0.5, 0.1, 0, 0.38, 0.24, 16), (0.5, 0.15, 0, 0.38, 0.24, 16))
    p.cloud("jacket", "boiler", "coat", 3, (0.5, 0.15, 0, 0.4, 0.31, 16), (0.5, 0.95, 0, 0.4, 0.31, 16))
    p.cloud("console", "boiler", "steel", 4, (0.8, 0.95, 0, 0.1, 0.3, 16), (0.8, 1.05, 0, 0.1, 0.3, 16))
    p.cloud("burner-door", "boiler", "iron", 5, (0.93, 0.52, 0, 0.03, 0.2, 16), (0.93, 0.88, 0, 0.03, 0.2, 16))
    p.branch("closure", "boiler", "steel", 6, (0.96, 0.7, 0, 0.12), (0.979, 0.7, 0, 0.12))
    p.cloud("cleanout", "boiler", "iron", 5, (0.915, 0.2, 0, 0.015, 0.2, 16), (0.915, 0.34, 0, 0.015, 0.2, 16))
    p.branch("flue", "boiler", "flue", 4, (-0.03, 0.78, 0, 0.075), (0.1, 0.78, 0, 0.075))
    p.dab("meter-0", "boiler", "iron", 6, (0.903, 0.995, -0.2), (0.005, 0.014, 0.025))
    p.dab("meter-1", "boiler", "iron", 6, (0.903, 0.995, -0.09), (0.005, 0.014, 0.025))
    p.dab("meter-2", "boiler", "iron", 6, (0.903, 0.995, 0.02), (0.005, 0.014, 0.025))
    p.dab("meter-3", "boiler", "iron", 6, (0.903, 0.995, 0.13), (0.005, 0.014, 0.025))


def scale100(p):
    p.cloud("sleeper-minus-0p22", "bearers", "foot", 1, (0.48, 0, -0.22, 0.5, 0.05, 16), (0.48, 0.1, -0.22, 0.5, 0.05, 16))
    p.cloud("sleeper-0p22", "bearers", "foot", 1, (0.48, 0, 0.22, 0.5, 0.05, 16), (0.48, 0.1, 0.22, 0.5, 0.05, 16))
    p.cloud("channels", "boiler", "steel", 2, (0.5, 0.1, 0, 0.38, 0.24, 16), (0.5, 0.15, 0, 0.38, 0.24, 16))
    p.cloud("jacket", "boiler", "coat", 3, (0.5, 0.15, 0, 0.4, 0.31, 16), (0.5, 0.95, 0, 0.4, 0.31, 16))
    p.cloud("console", "boiler", "steel", 4, (0.8, 0.95, 0, 0.1, 0.3, 16), (0.8, 1.05, 0, 0.1, 0.3, 16))
    p.cloud("burner-door", "boiler", "iron", 5, (0.93, 0.52, 0, 0.03, 0.2, 16), (0.93, 0.88, 0, 0.03, 0.2, 16))
    p.branch("closure", "boiler", "steel", 6, (0.96, 0.7, 0, 0.12), (0.979, 0.7, 0, 0.12))
    p.cloud("cleanout", "boiler", "iron", 5, (0.915, 0.2, 0, 0.015, 0.2, 16), (0.915, 0.34, 0, 0.015, 0.2, 16))
    p.branch("flue", "boiler", "flue", 4, (-0.03, 0.78, 0, 0.075), (0.1, 0.78, 0, 0.075))
    p.dab("meter-0", "boiler", "iron", 6, (0.903, 0.995, -0.2), (0.005, 0.014, 0.025))
    p.dab("meter-1", "boiler", "iron", 6, (0.903, 0.995, -0.09), (0.005, 0.014, 0.025))
    p.dab("meter-2", "boiler", "iron", 6, (0.903, 0.995, 0.02), (0.005, 0.014, 0.025))


def scale200(p):
    p.cloud("sleeper-minus-0p22", "bearers", "foot", 1, (0.48, 0, -0.22, 0.5, 0.05, 16), (0.48, 0.1, -0.22, 0.5, 0.05, 16))
    p.cloud("sleeper-0p22", "bearers", "foot", 1, (0.48, 0, 0.22, 0.5, 0.05, 16), (0.48, 0.1, 0.22, 0.5, 0.05, 16))
    p.cloud("channels", "boiler", "steel", 2, (0.5, 0.1, 0, 0.38, 0.24, 16), (0.5, 0.15, 0, 0.38, 0.24, 16))
    p.cloud("jacket", "boiler", "coat", 3, (0.5, 0.15, 0, 0.4, 0.31, 16), (0.5, 0.95, 0, 0.4, 0.31, 16))
    p.cloud("console", "boiler", "steel", 4, (0.8, 0.95, 0, 0.1, 0.3, 16), (0.8, 1.05, 0, 0.1, 0.3, 16))
    p.cloud("burner-door", "boiler", "iron", 5, (0.93, 0.52, 0, 0.03, 0.2, 16), (0.93, 0.88, 0, 0.03, 0.2, 16))
    p.branch("closure", "boiler", "steel", 6, (0.96, 0.7, 0, 0.12), (0.979, 0.7, 0, 0.12))
    p.cloud("cleanout", "boiler", "iron", 5, (0.915, 0.2, 0, 0.015, 0.2, 16), (0.915, 0.34, 0, 0.015, 0.2, 16))
    p.branch("flue", "boiler", "flue", 4, (-0.03, 0.78, 0, 0.075), (0.1, 0.78, 0, 0.075))
    p.dab("meter-0", "boiler", "iron", 6, (0.903, 0.995, -0.2), (0.005, 0.014, 0.025))
    p.dab("meter-1", "boiler", "iron", 6, (0.903, 0.995, -0.09), (0.005, 0.014, 0.025))


def scale500(p):
    p.cloud("sleeper-minus-0p22", "bearers", "foot", 1, (0.48, 0, -0.22, 0.5, 0.05, 16), (0.48, 0.1, -0.22, 0.5, 0.05, 16))
    p.cloud("sleeper-0p22", "bearers", "foot", 1, (0.48, 0, 0.22, 0.5, 0.05, 16), (0.48, 0.1, 0.22, 0.5, 0.05, 16))
    p.cloud("channels", "boiler", "steel", 2, (0.5, 0.1, 0, 0.38, 0.24, 16), (0.5, 0.15, 0, 0.38, 0.24, 16))
    p.cloud("jacket", "boiler", "coat", 3, (0.5, 0.15, 0, 0.4, 0.31, 16), (0.5, 0.95, 0, 0.4, 0.31, 16))
    p.cloud("console", "boiler", "steel", 4, (0.8, 0.95, 0, 0.1, 0.3, 16), (0.8, 1.05, 0, 0.1, 0.3, 16))
    p.cloud("burner-door", "boiler", "iron", 5, (0.93, 0.52, 0, 0.03, 0.2, 16), (0.93, 0.88, 0, 0.03, 0.2, 16))
    p.branch("closure", "boiler", "steel", 6, (0.96, 0.7, 0, 0.12), (0.979, 0.7, 0, 0.12))
    p.cloud("cleanout", "boiler", "iron", 5, (0.915, 0.2, 0, 0.015, 0.2, 16), (0.915, 0.34, 0, 0.015, 0.2, 16))
    p.branch("flue", "boiler", "flue", 4, (-0.03, 0.78, 0, 0.075), (0.1, 0.78, 0, 0.075))
    p.dab("meter-0", "boiler", "iron", 6, (0.903, 0.995, -0.2), (0.005, 0.014, 0.025))


draw("🧱️components/used-cast-iron-sectional-boiler", "boiler", PALETTE, [["Cast iron boiler with blanked burner door","Gusskessel mit verschlossener Brennertür"],["A raised control box crowns the jacket","Ein erhöhter Schaltkasten sitzt auf dem Mantel"]], [
    (50, scale50, [0.475,0,0.51,0.31,0.008], ["Burner flange and cleaning cover","Brennerflansch und Reinigungsdeckel"], ["Small drain threads","Kleine Entleergewinde"]),
    (100, scale100, [0.475,0,0.51,0.31,0.008], ["Dark door on green jacket","Dunkle Tür am grünen Mantel"], ["Small drain threads","Kleine Entleergewinde"]),
    (200, scale200, [0.475,0,0.51,0.31,0.008], ["Service end and flue stub","Wartungsseite und Abgasstutzen"], ["Small drain threads","Kleine Entleergewinde"]),
    (500, scale500, [0.475,0,0.51,0.31,0.008], ["Compact jacket on bearers","Kompakter Mantel auf Hölzern"], ["Small drain threads","Kleine Entleergewinde"]),
])
