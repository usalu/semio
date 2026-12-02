"""🎨 Brass unions flank a red cast circulator"""
from garden import draw

PALETTE = {
    "body": ("cast-iron", "alizarin-pale", .84),
    "motor": ("aluminium", "shadow-blue", .78),
    "tail": ("copper", "burnt-sienna-pale", .84),
    "union": ("brass", "yellow-ochre", .82),
    "terminal": ("polyamide", "sepia", .83),
    "glass": ("window-glass", "ultramarine-pale", .77),
}


def scale50(p):
    p.branch("copper-pipe", "housing", "tail", 2, (-0.11, 0.051, 0, 0.014), (0.11, 0.051, 0, 0.014))
    p.branch("hex-union-left", "housing", "union", 3, (-0.094, 0.051, 0, 0.023), (-0.07, 0.051, 0, 0.023))
    p.branch("hex-union-right", "housing", "union", 3, (0.07, 0.051, 0, 0.023), (0.094, 0.051, 0, 0.023))
    p.dab("asymmetric-volute", "housing", "body", 4, (0.003, 0.049, -0.003), (0.066, 0.049, 0.043))
    p.dab("motor-can", "motor", "motor", 5, (0, 0.052, 0.025), (0.047, 0.047, 0.042))
    p.dab("sight-glass", "motor", "glass", 6, (0, 0.052, 0.064), (0.019, 0.019, 0.003))
    p.branch("rotor-needle", "rotor", "terminal", 7, (0, 0.052, 0.066, 0.002), (0.01, 0.058, 0.066, 0.002))
    p.cloud("terminal-box", "terminal", "terminal", 5, (0.0015, 0.087, -0.0125, 0.0345, 0.0265, 16), (0.0015, 0.126, -0.0125, 0.0345, 0.0265, 16))
    p.dab("fastener-1", "motor", "terminal", 6, (-0.027, 0.023, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-2", "motor", "terminal", 6, (0.028, 0.023, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-3", "motor", "terminal", 6, (-0.027, 0.081, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-4", "motor", "terminal", 6, (0.027, 0.081, 0.054), (0.004, 0.004, 0.005))
    p.dab("rear-cap", "housing", "body", 3, (0.001, 0.053, -0.044), (0.033, 0.032, 0.023))


def scale100(p):
    p.branch("copper-pipe", "housing", "tail", 2, (-0.11, 0.051, 0, 0.014), (0.11, 0.051, 0, 0.014))
    p.branch("hex-union-left", "housing", "union", 3, (-0.094, 0.051, 0, 0.023), (-0.07, 0.051, 0, 0.023))
    p.branch("hex-union-right", "housing", "union", 3, (0.07, 0.051, 0, 0.023), (0.094, 0.051, 0, 0.023))
    p.dab("asymmetric-volute", "housing", "body", 4, (0.003, 0.049, -0.003), (0.066, 0.049, 0.043))
    p.dab("motor-can", "motor", "motor", 5, (0, 0.052, 0.025), (0.047, 0.047, 0.042))
    p.dab("sight-glass", "motor", "glass", 6, (0, 0.052, 0.064), (0.019, 0.019, 0.003))
    p.branch("rotor-needle", "rotor", "terminal", 7, (0, 0.052, 0.066, 0.002), (0.01, 0.058, 0.066, 0.002))
    p.cloud("terminal-box", "terminal", "terminal", 5, (0.0015, 0.087, -0.0125, 0.0345, 0.0265, 16), (0.0015, 0.126, -0.0125, 0.0345, 0.0265, 16))
    p.dab("fastener-1", "motor", "terminal", 6, (-0.027, 0.023, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-2", "motor", "terminal", 6, (0.028, 0.023, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-3", "motor", "terminal", 6, (-0.027, 0.081, 0.054), (0.004, 0.004, 0.005))
    p.dab("fastener-4", "motor", "terminal", 6, (0.027, 0.081, 0.054), (0.004, 0.004, 0.005))
    p.dab("rear-cap", "housing", "body", 3, (0.001, 0.053, -0.044), (0.033, 0.032, 0.023))


def scale200(p):
    p.branch("copper-pipe", "housing", "tail", 2, (-0.11, 0.051, 0, 0.014), (0.11, 0.051, 0, 0.014))
    p.branch("hex-union-left", "housing", "union", 3, (-0.094, 0.051, 0, 0.023), (-0.07, 0.051, 0, 0.023))
    p.branch("hex-union-right", "housing", "union", 3, (0.07, 0.051, 0, 0.023), (0.094, 0.051, 0, 0.023))
    p.dab("asymmetric-volute", "housing", "body", 4, (0.003, 0.049, -0.003), (0.066, 0.049, 0.043))
    p.dab("motor-can", "motor", "motor", 5, (0, 0.052, 0.025), (0.047, 0.047, 0.042))
    p.dab("sight-glass", "motor", "glass", 6, (0, 0.052, 0.064), (0.019, 0.019, 0.003))
    p.branch("rotor-needle", "rotor", "terminal", 7, (0, 0.052, 0.066, 0.002), (0.01, 0.058, 0.066, 0.002))
    p.cloud("terminal-box", "terminal", "terminal", 5, (0.0015, 0.087, -0.0125, 0.0345, 0.0265, 16), (0.0015, 0.126, -0.0125, 0.0345, 0.0265, 16))
    p.dab("rear-cap", "housing", "body", 3, (0.001, 0.053, -0.044), (0.033, 0.032, 0.023))


def scale500(p):
    p.branch("copper-pipe", "housing", "tail", 2, (-0.11, 0.051, 0, 0.014), (0.11, 0.051, 0, 0.014))
    p.branch("hex-union-left", "housing", "union", 3, (-0.094, 0.051, 0, 0.023), (-0.07, 0.051, 0, 0.023))
    p.branch("hex-union-right", "housing", "union", 3, (0.07, 0.051, 0, 0.023), (0.094, 0.051, 0, 0.023))
    p.dab("asymmetric-volute", "housing", "body", 4, (0.003, 0.049, -0.003), (0.066, 0.049, 0.043))
    p.dab("motor-can", "motor", "motor", 5, (0, 0.052, 0.025), (0.047, 0.047, 0.042))
    p.dab("sight-glass", "motor", "glass", 6, (0, 0.052, 0.064), (0.019, 0.019, 0.003))
    p.branch("rotor-needle", "rotor", "terminal", 7, (0, 0.052, 0.066, 0.002), (0.01, 0.058, 0.066, 0.002))
    p.cloud("terminal-box", "terminal", "terminal", 5, (0.0015, 0.087, -0.0125, 0.0345, 0.0265, 16), (0.0015, 0.126, -0.0125, 0.0345, 0.0265, 16))
    p.dab("rear-cap", "housing", "body", 3, (0.001, 0.053, -0.044), (0.033, 0.032, 0.023))


draw("🔌️appliances/circulation-pump", "housing", PALETTE, [["Brass unions flank a red cast circulator","Messingverschraubungen flankieren einen roten Gusszirkulator"],["The motor sight glass faces the viewer","Das Schauglas des Motors weist zum Betrachter"]], [
    (50, scale50, [0,0,0.104,0.062,0.001], ["Four bolts secure the motor face","Vier Schrauben halten die Motorfront"], ["Fine casting pores fade into red pigment","Feine Gussporen gehen im roten Pigment auf"]),
    (100, scale100, [0,0,0.104,0.062,0.001], ["Copper tails emerge from both unions","Kupferenden ragen aus beiden Verschraubungen"], ["Fine casting pores fade into red pigment","Feine Gussporen gehen im roten Pigment auf"]),
    (200, scale200, [0,0,0.104,0.062,0.001], ["The motor sight glass faces the viewer","Das Schauglas des Motors weist zum Betrachter"], ["Fine casting pores fade into red pigment","Feine Gussporen gehen im roten Pigment auf"]),
    (500, scale500, [0,0,0.104,0.062,0.001], ["Brass unions flank a red cast circulator","Messingverschraubungen flankieren einen roten Gusszirkulator"], ["Fine casting pores fade into red pigment","Feine Gussporen gehen im roten Pigment auf"]),
])
