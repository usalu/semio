"""🎨 A brass elbow carries a white thermostatic head"""
from garden import draw

PALETTE = {
    "br": ("brass", "yellow-ochre", .8),
    "pl": ("abs-plastic", "paper", .8),
    "ix": ("abs-plastic", "neutral-tint", .8),
}


def scale50(p):
    p.cloud("pipe", "body", "br", 2, (0, -0.08, 0, 0.01, 0.01), (0, -0.02, 0, 0.011, 0.011))
    p.cloud("inlet-nut", "body", "br", 3, (0, -0.043, 0, 0.014, 0.014, 5), (0, -0.029, 0, 0.014, 0.014, 5))
    p.dab("elbow", "body", "br", 4, (0, 0, -0.003), (0.016, 0.015, 0.022))
    p.branch("tail", "body", "br", 4, (0.006, 0, 0, 0.013), (0.031, 0, 0, 0.014), (0.056, 0, 0, 0.009))
    p.branch("collar", "head", "ix", 5, (0, 0, -0.024, 0.018), (0, 0, -0.041, 0.023))
    p.branch("ribbed-knob", "knob", "pl", 6, (0, 0, -0.037, 0.024), (0.001, 0, -0.055, 0.026), (0, 0, -0.076, 0.025), (0, 0, -0.092, 0.022))
    p.branch("groove44", "knob", "ix", 7, (0, 0.023, -0.044, 0.0015), (0.011, 0.02, -0.044, 0.0015))
    p.branch("groove54", "knob", "ix", 7, (0, 0.023, -0.054, 0.0015), (0.011, 0.02, -0.054, 0.0015))
    p.branch("groove64", "knob", "ix", 7, (0, 0.023, -0.064, 0.0015), (0.011, 0.02, -0.064, 0.0015))
    p.branch("groove74", "knob", "ix", 7, (0, 0.023, -0.074, 0.0015), (0.011, 0.02, -0.074, 0.0015))
    p.dab("index", "knob", "ix", 7, (0, 0.006, -0.093), (0.005, 0.002, 0.001))


def scale100(p):
    p.cloud("pipe", "body", "br", 2, (0, -0.08, 0, 0.01, 0.01), (0, -0.02, 0, 0.011, 0.011))
    p.cloud("inlet-nut", "body", "br", 3, (0, -0.043, 0, 0.014, 0.014, 5), (0, -0.029, 0, 0.014, 0.014, 5))
    p.dab("elbow", "body", "br", 4, (0, 0, -0.003), (0.016, 0.015, 0.022))
    p.branch("tail", "body", "br", 4, (0.006, 0, 0, 0.013), (0.031, 0, 0, 0.014), (0.056, 0, 0, 0.009))
    p.branch("collar", "head", "ix", 5, (0, 0, -0.024, 0.018), (0, 0, -0.041, 0.023))
    p.branch("ribbed-knob", "knob", "pl", 6, (0, 0, -0.037, 0.024), (0.001, 0, -0.055, 0.026), (0, 0, -0.076, 0.025), (0, 0, -0.092, 0.022))
    p.branch("groove45", "knob", "ix", 7, (0, 0.023, -0.045, 0.0015), (0.011, 0.02, -0.045, 0.0015))
    p.branch("groove60", "knob", "ix", 7, (0, 0.023, -0.06, 0.0015), (0.011, 0.02, -0.06, 0.0015))
    p.branch("groove75", "knob", "ix", 7, (0, 0.023, -0.075, 0.0015), (0.011, 0.02, -0.075, 0.0015))
    p.dab("index", "knob", "ix", 7, (0, 0.006, -0.093), (0.005, 0.002, 0.001))


def scale200(p):
    p.cloud("pipe", "body", "br", 2, (0, -0.08, 0, 0.01, 0.01), (0, -0.02, 0, 0.011, 0.011))
    p.cloud("inlet-nut", "body", "br", 3, (0, -0.043, 0, 0.014, 0.014, 5), (0, -0.029, 0, 0.014, 0.014, 5))
    p.dab("elbow", "body", "br", 4, (0, 0, -0.003), (0.016, 0.015, 0.022))
    p.branch("tail", "body", "br", 4, (0.006, 0, 0, 0.013), (0.031, 0, 0, 0.014), (0.056, 0, 0, 0.009))
    p.branch("collar", "head", "ix", 5, (0, 0, -0.024, 0.018), (0, 0, -0.041, 0.023))
    p.branch("ribbed-knob", "knob", "pl", 6, (0, 0, -0.037, 0.024), (0.001, 0, -0.055, 0.026), (0, 0, -0.076, 0.025), (0, 0, -0.092, 0.022))
    p.branch("groove50", "knob", "ix", 7, (0, 0.023, -0.05, 0.0015), (0.011, 0.02, -0.05, 0.0015))
    p.branch("groove68", "knob", "ix", 7, (0, 0.023, -0.068, 0.0015), (0.011, 0.02, -0.068, 0.0015))
    p.dab("index", "knob", "ix", 7, (0, 0.006, -0.093), (0.005, 0.002, 0.001))


def scale500(p):
    p.cloud("pipe", "body", "br", 2, (0, -0.08, 0, 0.01, 0.01), (0, -0.02, 0, 0.011, 0.011))
    p.cloud("inlet-nut", "body", "br", 3, (0, -0.043, 0, 0.014, 0.014, 5), (0, -0.029, 0, 0.014, 0.014, 5))
    p.dab("elbow", "body", "br", 4, (0, 0, -0.003), (0.016, 0.015, 0.022))
    p.branch("tail", "body", "br", 4, (0.006, 0, 0, 0.013), (0.031, 0, 0, 0.014), (0.056, 0, 0, 0.009))
    p.branch("collar", "head", "ix", 5, (0, 0, -0.024, 0.018), (0, 0, -0.041, 0.023))
    p.branch("ribbed-knob", "knob", "pl", 6, (0, 0, -0.037, 0.024), (0.001, 0, -0.055, 0.026), (0, 0, -0.076, 0.025), (0, 0, -0.092, 0.022))
    p.branch("groove55", "knob", "ix", 7, (0, 0.023, -0.055, 0.0015), (0.011, 0.02, -0.055, 0.0015))
    p.dab("index", "knob", "ix", 7, (0, 0.006, -0.093), (0.005, 0.002, 0.001))


draw("🔌️appliances/thermostatic-radiator-valve", "body", PALETTE, [["A brass elbow carries a white thermostatic head","Ein Messingwinkel trägt einen weißen Thermostatkopf"],["The cap projects at right angles to the pipe","Die Kappe steht rechtwinklig zum Rohr"]], [
    (50, scale50, [0.012,-0.02,0.042,0.052,0.001], ["Pipe and hex nut","Rohr und Sechskant"], ["Fine numbers merge at page size","Feine Zahlen verschwimmen im Druck"]),
    (100, scale100, [0.012,-0.02,0.042,0.052,0.001], ["A dark scale ring","Ein dunkler Skalenring"], ["Fine numbers merge at page size","Feine Zahlen verschwimmen im Druck"]),
    (200, scale200, [0.012,-0.02,0.042,0.052,0.001], ["A clear index","Ein klarer Index"], ["Fine numbers merge at page size","Feine Zahlen verschwimmen im Druck"]),
    (500, scale500, [0.012,-0.02,0.042,0.052,0.001], ["Two perpendicular strokes","Zwei senkrechte Striche"], ["Fine numbers merge at page size","Feine Zahlen verschwimmen im Druck"]),
])
