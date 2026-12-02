"""🎨 A wall thermostat combines an LCD and a round set-point dial"""
from garden import draw

PALETTE = {
    "shell": ("abs-plastic", "paper", .91),
    "lcd": ("lcd-glass", "shadow-blue", .77),
    "led": ("led-lens", "alizarin-pale", .83),
    "ink": ("circuit-board", "neutral-tint", .78),
}


def scale50(p):
    p.cloud("wall-case", "housing", "shell", 3, (0, -0.045, 0, 0.041, 0.012, 9), (0, -0.041, 0, 0.045, 0.0135, 10), (0, 0.041, 0, 0.045, 0.0135, 10), (0, 0.045, 0, 0.041, 0.012, 9))
    p.cloud("display", "housing", "lcd", 4, (-0.0035, 0.009, -0.013, 0.0275, 0.001, 16), (-0.0035, 0.033, -0.013, 0.0275, 0.001, 16))
    p.dab("heater-call", "housing", "led", 5, (0.032, 0.024, -0.012), (0.003, 0.003, 0.0015))
    p.dab("setpoint-dial", "dial", "lcd", 5, (0, -0.015, -0.011), (0.018, 0.018, 0.003))
    p.branch("setpoint-marker", "dial", "ink", 6, (0, -0.014, -0.014, 0.001), (0.009, -0.022, -0.014, 0.001))
    p.cloud("lcd-segment-1", "housing", "ink", 6, (-0.015, 0.016, -0.0145, 0.002, 0.0005, 16), (-0.015, 0.027, -0.0145, 0.002, 0.0005, 16))
    p.cloud("lcd-segment-2", "housing", "ink", 6, (-0.003, 0.016, -0.0145, 0.002, 0.0005, 16), (-0.003, 0.027, -0.0145, 0.002, 0.0005, 16))
    p.cloud("lcd-segment-3", "housing", "ink", 6, (0.01, 0.016, -0.0145, 0.002, 0.0005, 16), (0.01, 0.027, -0.0145, 0.002, 0.0005, 16))


def scale100(p):
    p.cloud("wall-case", "housing", "shell", 3, (0, -0.045, 0, 0.041, 0.012, 9), (0, -0.041, 0, 0.045, 0.0135, 10), (0, 0.041, 0, 0.045, 0.0135, 10), (0, 0.045, 0, 0.041, 0.012, 9))
    p.cloud("display", "housing", "lcd", 4, (-0.0035, 0.009, -0.013, 0.0275, 0.001, 16), (-0.0035, 0.033, -0.013, 0.0275, 0.001, 16))
    p.dab("heater-call", "housing", "led", 5, (0.032, 0.024, -0.012), (0.003, 0.003, 0.0015))
    p.dab("setpoint-dial", "dial", "lcd", 5, (0, -0.015, -0.011), (0.018, 0.018, 0.003))
    p.branch("setpoint-marker", "dial", "ink", 6, (0, -0.014, -0.014, 0.001), (0.009, -0.022, -0.014, 0.001))
    p.cloud("lcd-segment-1", "housing", "ink", 6, (-0.015, 0.016, -0.0145, 0.002, 0.0005, 16), (-0.015, 0.027, -0.0145, 0.002, 0.0005, 16))
    p.cloud("lcd-segment-2", "housing", "ink", 6, (-0.003, 0.016, -0.0145, 0.002, 0.0005, 16), (-0.003, 0.027, -0.0145, 0.002, 0.0005, 16))
    p.cloud("lcd-segment-3", "housing", "ink", 6, (0.01, 0.016, -0.0145, 0.002, 0.0005, 16), (0.01, 0.027, -0.0145, 0.002, 0.0005, 16))


def scale200(p):
    p.cloud("wall-case", "housing", "shell", 3, (0, -0.045, 0, 0.041, 0.012, 9), (0, -0.041, 0, 0.045, 0.0135, 10), (0, 0.041, 0, 0.045, 0.0135, 10), (0, 0.045, 0, 0.041, 0.012, 9))
    p.cloud("display", "housing", "lcd", 4, (-0.0035, 0.009, -0.013, 0.0275, 0.001, 16), (-0.0035, 0.033, -0.013, 0.0275, 0.001, 16))
    p.dab("heater-call", "housing", "led", 5, (0.032, 0.024, -0.012), (0.003, 0.003, 0.0015))
    p.dab("setpoint-dial", "dial", "lcd", 5, (0, -0.015, -0.011), (0.018, 0.018, 0.003))
    p.branch("setpoint-marker", "dial", "ink", 6, (0, -0.014, -0.014, 0.001), (0.009, -0.022, -0.014, 0.001))


def scale500(p):
    p.cloud("wall-case", "housing", "shell", 3, (0, -0.045, 0, 0.041, 0.012, 9), (0, -0.041, 0, 0.045, 0.0135, 10), (0, 0.041, 0, 0.045, 0.0135, 10), (0, 0.045, 0, 0.041, 0.012, 9))
    p.cloud("display", "housing", "lcd", 4, (-0.0035, 0.009, -0.013, 0.0275, 0.001, 16), (-0.0035, 0.033, -0.013, 0.0275, 0.001, 16))
    p.dab("heater-call", "housing", "led", 5, (0.032, 0.024, -0.012), (0.003, 0.003, 0.0015))
    p.dab("setpoint-dial", "dial", "lcd", 5, (0, -0.015, -0.011), (0.018, 0.018, 0.003))
    p.branch("setpoint-marker", "dial", "ink", 6, (0, -0.014, -0.014, 0.001), (0.009, -0.022, -0.014, 0.001))


draw("🔌️appliances/room-thermostat", "housing", PALETTE, [["A wall thermostat combines an LCD and a round set-point dial","Ein Wandthermostat vereint LCD und runden Sollwertsteller"],["A small heating lamp sits beside the display","Eine kleine Heizleuchte sitzt neben der Anzeige"]], [
    (50, scale50, [0,0,0.041,0.013,0.001], ["A dark pointer marks the dial","Ein dunkler Zeiger markiert den Drehknopf"], ["Small legends turn into short strokes","Kleine Legenden werden zu kurzen Strichen"]),
    (100, scale100, [0,0,0.041,0.013,0.001], ["A red lamp indicates the heat call","Ein roter Punkt zeigt die Wärmeanforderung"], ["Small legends turn into short strokes","Kleine Legenden werden zu kurzen Strichen"]),
    (200, scale200, [0,0,0.041,0.013,0.001], ["A small heating lamp sits beside the display","Eine kleine Heizleuchte sitzt neben der Anzeige"], ["Small legends turn into short strokes","Kleine Legenden werden zu kurzen Strichen"]),
    (500, scale500, [0,0,0.041,0.013,0.001], ["A wall thermostat combines an LCD and a round set-point dial","Ein Wandthermostat vereint LCD und runden Sollwertsteller"], ["Small legends turn into short strokes","Kleine Legenden werden zu kurzen Strichen"]),
])
