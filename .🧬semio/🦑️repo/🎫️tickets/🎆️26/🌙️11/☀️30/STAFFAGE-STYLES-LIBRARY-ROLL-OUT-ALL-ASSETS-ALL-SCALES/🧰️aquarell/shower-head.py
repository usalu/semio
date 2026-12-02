"""🎨 A long shower hose loops beneath a chrome rail"""
from garden import draw

PALETTE = {
    "chrome": ("chrome", "shadow-blue", .78),
    "plastic": ("abs-chrome", "ultramarine-pale", .77),
    "hose": ("epdm-hose", "neutral-tint", .8),
    "nozzle": ("rubber-nozzle", "sepia", .79),
}


def scale50(p):
    p.cloud("chrome-riser", "rail", "chrome", 3, (0.037, 0.012, 0, 0.011, 0.011), (0.037, 0.712, 0, 0.011, 0.011))
    p.branch("wall-bracket-low", "rail", "chrome", 3, (0, 0.029, 0, 0.014), (0.037, 0.029, 0, 0.014))
    p.branch("wall-bracket-high", "rail", "chrome", 3, (0, 0.687, 0, 0.014), (0.037, 0.687, 0, 0.014))
    p.branch("wall-elbow", "elbow", "chrome", 4, (0.006, 0.042, -0.1, 0.022), (0.044, 0.042, -0.1, 0.021), (0.055, 0.019, -0.1, 0.014))
    p.dab("lever", "lever", "plastic", 5, (0.047, 0.048, -0.116), (0.021, 0.009, 0.019))
    p.branch("hose-loop", "hose", "hose", 4, (0.095, 0.586, 0, 0.008), (0.101, 0.188, -0.01, 0.008), (0.104, -0.172, -0.028, 0.008), (0.096, -0.275, -0.059, 0.008), (0.08, -0.29, -0.075, 0.008), (0.064, -0.259, -0.088, 0.008), (0.053, -0.12, -0.101, 0.008), (0.054, 0.02, -0.1, 0.008))
    p.branch("slide-clamp", "holder", "chrome", 5, (0.034, 0.62, 0, 0.022), (0.104, 0.62, 0, 0.022))
    p.branch("hand-shower-stem", "shower", "plastic", 5, (0.095, 0.589, 0, 0.014), (0.139, 0.711, 0, 0.017), (0.181, 0.791, 0, 0.02))
    p.dab("shower-rose", "head", "chrome", 6, (0.183, 0.791, 0), (0.035, 0.048, 0.055))
    p.dab("nozzle-0", "head", "nozzle", 7, (0.209, 0.821, 0), (0.003, 0.003, 0.003))
    p.dab("nozzle-1", "head", "nozzle", 7, (0.209, 0.81422, 0.02507), (0.003, 0.003, 0.003))
    p.dab("nozzle-2", "head", "nozzle", 7, (0.209, 0.79704, 0.03841), (0.003, 0.003, 0.003))
    p.dab("nozzle-3", "head", "nozzle", 7, (0.209, 0.7775, 0.03377), (0.003, 0.003, 0.003))
    p.dab("nozzle-4", "head", "nozzle", 7, (0.209, 0.76475, 0.01334), (0.003, 0.003, 0.003))
    p.dab("nozzle-5", "head", "nozzle", 7, (0.209, 0.76475, -0.01334), (0.003, 0.003, 0.003))
    p.dab("nozzle-6", "head", "nozzle", 7, (0.209, 0.7775, -0.03377), (0.003, 0.003, 0.003))
    p.dab("nozzle-7", "head", "nozzle", 7, (0.209, 0.79704, -0.03841), (0.003, 0.003, 0.003))
    p.dab("nozzle-8", "head", "nozzle", 7, (0.209, 0.81422, -0.02507), (0.003, 0.003, 0.003))


def scale100(p):
    p.cloud("chrome-riser", "rail", "chrome", 3, (0.037, 0.012, 0, 0.011, 0.011), (0.037, 0.712, 0, 0.011, 0.011))
    p.branch("wall-bracket-low", "rail", "chrome", 3, (0, 0.029, 0, 0.014), (0.037, 0.029, 0, 0.014))
    p.branch("wall-bracket-high", "rail", "chrome", 3, (0, 0.687, 0, 0.014), (0.037, 0.687, 0, 0.014))
    p.branch("wall-elbow", "elbow", "chrome", 4, (0.006, 0.042, -0.1, 0.022), (0.044, 0.042, -0.1, 0.021), (0.055, 0.019, -0.1, 0.014))
    p.dab("lever", "lever", "plastic", 5, (0.047, 0.048, -0.116), (0.021, 0.009, 0.019))
    p.branch("hose-loop", "hose", "hose", 4, (0.095, 0.586, 0, 0.008), (0.101, 0.188, -0.01, 0.008), (0.104, -0.172, -0.028, 0.008), (0.096, -0.275, -0.059, 0.008), (0.08, -0.29, -0.075, 0.008), (0.064, -0.259, -0.088, 0.008), (0.053, -0.12, -0.101, 0.008), (0.054, 0.02, -0.1, 0.008))
    p.branch("slide-clamp", "holder", "chrome", 5, (0.034, 0.62, 0, 0.022), (0.104, 0.62, 0, 0.022))
    p.branch("hand-shower-stem", "shower", "plastic", 5, (0.095, 0.589, 0, 0.014), (0.139, 0.711, 0, 0.017), (0.181, 0.791, 0, 0.02))
    p.dab("shower-rose", "head", "chrome", 6, (0.183, 0.791, 0), (0.035, 0.048, 0.055))
    p.dab("nozzle-0", "head", "nozzle", 7, (0.209, 0.821, 0), (0.003, 0.003, 0.003))
    p.dab("nozzle-1", "head", "nozzle", 7, (0.209, 0.81008, 0.03049), (0.003, 0.003, 0.003))
    p.dab("nozzle-2", "head", "nozzle", 7, (0.209, 0.78555, 0.03802), (0.003, 0.003, 0.003))
    p.dab("nozzle-3", "head", "nozzle", 7, (0.209, 0.76587, 0.01692), (0.003, 0.003, 0.003))
    p.dab("nozzle-4", "head", "nozzle", 7, (0.209, 0.76587, -0.01692), (0.003, 0.003, 0.003))
    p.dab("nozzle-5", "head", "nozzle", 7, (0.209, 0.78555, -0.03802), (0.003, 0.003, 0.003))
    p.dab("nozzle-6", "head", "nozzle", 7, (0.209, 0.81008, -0.03049), (0.003, 0.003, 0.003))


def scale200(p):
    p.cloud("chrome-riser", "rail", "chrome", 3, (0.037, 0.012, 0, 0.011, 0.011), (0.037, 0.712, 0, 0.011, 0.011))
    p.branch("wall-bracket-low", "rail", "chrome", 3, (0, 0.029, 0, 0.014), (0.037, 0.029, 0, 0.014))
    p.branch("wall-bracket-high", "rail", "chrome", 3, (0, 0.687, 0, 0.014), (0.037, 0.687, 0, 0.014))
    p.branch("wall-elbow", "elbow", "chrome", 4, (0.006, 0.042, -0.1, 0.022), (0.044, 0.042, -0.1, 0.021), (0.055, 0.019, -0.1, 0.014))
    p.dab("lever", "lever", "plastic", 5, (0.047, 0.048, -0.116), (0.021, 0.009, 0.019))
    p.branch("hose-loop", "hose", "hose", 4, (0.095, 0.586, 0, 0.008), (0.101, 0.188, -0.01, 0.008), (0.104, -0.172, -0.028, 0.008), (0.096, -0.275, -0.059, 0.008), (0.08, -0.29, -0.075, 0.008), (0.064, -0.259, -0.088, 0.008), (0.053, -0.12, -0.101, 0.008), (0.054, 0.02, -0.1, 0.008))
    p.branch("slide-clamp", "holder", "chrome", 5, (0.034, 0.62, 0, 0.022), (0.104, 0.62, 0, 0.022))
    p.branch("hand-shower-stem", "shower", "plastic", 5, (0.095, 0.589, 0, 0.014), (0.139, 0.711, 0, 0.017), (0.181, 0.791, 0, 0.02))
    p.dab("shower-rose", "head", "chrome", 6, (0.183, 0.791, 0), (0.035, 0.048, 0.055))
    p.dab("nozzle-0", "head", "nozzle", 7, (0.209, 0.821, 0), (0.003, 0.003, 0.003))
    p.dab("nozzle-1", "head", "nozzle", 7, (0.209, 0.80096, 0.03709), (0.003, 0.003, 0.003))
    p.dab("nozzle-2", "head", "nozzle", 7, (0.209, 0.76854, 0.02292), (0.003, 0.003, 0.003))
    p.dab("nozzle-3", "head", "nozzle", 7, (0.209, 0.76854, -0.02292), (0.003, 0.003, 0.003))
    p.dab("nozzle-4", "head", "nozzle", 7, (0.209, 0.80096, -0.03709), (0.003, 0.003, 0.003))


def scale500(p):
    p.cloud("chrome-riser", "rail", "chrome", 3, (0.037, 0.012, 0, 0.011, 0.011), (0.037, 0.712, 0, 0.011, 0.011))
    p.branch("wall-bracket-low", "rail", "chrome", 3, (0, 0.029, 0, 0.014), (0.037, 0.029, 0, 0.014))
    p.branch("wall-bracket-high", "rail", "chrome", 3, (0, 0.687, 0, 0.014), (0.037, 0.687, 0, 0.014))
    p.branch("wall-elbow", "elbow", "chrome", 4, (0.006, 0.042, -0.1, 0.022), (0.044, 0.042, -0.1, 0.021), (0.055, 0.019, -0.1, 0.014))
    p.dab("lever", "lever", "plastic", 5, (0.047, 0.048, -0.116), (0.021, 0.009, 0.019))
    p.branch("hose-loop", "hose", "hose", 4, (0.095, 0.586, 0, 0.008), (0.101, 0.188, -0.01, 0.008), (0.104, -0.172, -0.028, 0.008), (0.096, -0.275, -0.059, 0.008), (0.08, -0.29, -0.075, 0.008), (0.064, -0.259, -0.088, 0.008), (0.053, -0.12, -0.101, 0.008), (0.054, 0.02, -0.1, 0.008))
    p.branch("slide-clamp", "holder", "chrome", 5, (0.034, 0.62, 0, 0.022), (0.104, 0.62, 0, 0.022))
    p.branch("hand-shower-stem", "shower", "plastic", 5, (0.095, 0.589, 0, 0.014), (0.139, 0.711, 0, 0.017), (0.181, 0.791, 0, 0.02))
    p.dab("shower-rose", "head", "chrome", 6, (0.183, 0.791, 0), (0.035, 0.048, 0.055))
    p.dab("nozzle-0", "head", "nozzle", 7, (0.209, 0.821, 0), (0.003, 0.003, 0.003))
    p.dab("nozzle-1", "head", "nozzle", 7, (0.209, 0.7775, 0.03377), (0.003, 0.003, 0.003))
    p.dab("nozzle-2", "head", "nozzle", 7, (0.209, 0.7775, -0.03377), (0.003, 0.003, 0.003))


draw("🔌️appliances/shower-head", "rail", PALETTE, [["A long shower hose loops beneath a chrome rail","Ein langer Brauseschlauch hängt als Schleife unter einer Chromstange"],["The hand shower tilts out from its sliding holder","Die Handbrause neigt sich aus ihrem Schieber"]], [
    (50, scale50, [0.087,-0.037,0.103,0.08,0.003], ["The spray face carries small dark nozzles","Die Strahlscheibe trägt kleine dunkle Düsen"], ["Fine hose ribs merge into a grey stroke","Feine Schlauchrippen werden zum grauen Strich"]),
    (100, scale100, [0.087,-0.037,0.103,0.08,0.003], ["The hose returns to the wall elbow","Der Schlauch kehrt zum Wandanschluss zurück"], ["Fine hose ribs merge into a grey stroke","Feine Schlauchrippen werden zum grauen Strich"]),
    (200, scale200, [0.087,-0.037,0.103,0.08,0.003], ["The hand shower tilts out from its sliding holder","Die Handbrause neigt sich aus ihrem Schieber"], ["Fine hose ribs merge into a grey stroke","Feine Schlauchrippen werden zum grauen Strich"]),
    (500, scale500, [0.087,-0.037,0.103,0.08,0.003], ["A long shower hose loops beneath a chrome rail","Ein langer Brauseschlauch hängt als Schleife unter einer Chromstange"], ["Fine hose ribs merge into a grey stroke","Feine Schlauchrippen werden zum grauen Strich"]),
])
