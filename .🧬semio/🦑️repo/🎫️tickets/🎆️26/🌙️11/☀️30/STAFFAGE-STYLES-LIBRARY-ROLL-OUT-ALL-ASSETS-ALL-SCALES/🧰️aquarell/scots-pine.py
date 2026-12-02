"""🌿 An orange upper trunk carries loose horizontal needle plates"""
from garden import draw

PALETTE = {
    "grey": ("pine-bark-lower", "sepia", .76),
    "plate": ("pine-bark-lower", "neutral-tint", .75),
    "orange": ("pine-bark-upper", "burnt-sienna", .86),
    "sun": ("pine-needles-sun", "sap-green-pale", .77),
    "green": ("pine-needles-shade", "sap-green", .89),
    "blue": ("pine-needles-shade", "shadow-blue", .7),
}


def scale50(p):
    p.cloud("grey-bole", "trunk-1", "grey", 1, (-0.04, 0, 0, 0.5, 0.47), (0.025, 0.61, 0, 0.33, 0.31), (0, 5.61, 0.01, 0.256, 0.242), (0, 8.07, 0, 0.214, 0.205))
    p.cloud("orange-bole", "trunk-2", "orange", 2, (0, 7.36, 0, 0.241, 0.237), (-0.045, 11.72, 0.018, 0.214, 0.207), (-0.1, 13.42, 0, 0.193, 0.182), (-0.068, 17.64, 0, 0.152, 0.146), (-0.09, 20.44, 0, 0.074, 0.068))
    p.branch("dead-stub-w", "stub-w", "grey", 2, (0, 5.61, 0, 0.139), (-0.3657, 5.8, 0.071, 0.091), (-0.53, 5.93, 0.1, 0.049))
    p.branch("dead-stub-e", "stub-e", "grey", 2, (0, 6.6, 0, 0.139), (0.3933, 6.79, -0.0639, 0.091), (0.57, 6.92, -0.09, 0.049))
    p.cloud("bark-plate", "trunk-1", "plate", 3, (0.064, 1.02, 0.291, 0.07, 0.033), (0.09, 2.11, 0.26, 0.061, 0.022), (0.041, 2.74, 0.244, 0.041, 0.018))
    p.branch("upturned-arm-w3", "limb-w3", "orange", 2, (-0.08, 11.91, 0, 0.19), (-1.2466, 12.25, 0.6068, 0.153), (-2.0054, 12.5, 1.1644, 0.113), (-2.71, 13.48, 1.64, 0.081))
    p.dab("needle-plate-w3", "pl-w3", "green", 4, (-2.71, 13.93, 1.64), (2.73, 0.91, 1.94))
    p.branch("upturned-arm-e3", "limb-e3", "orange", 2, (-0.08, 12.7, 0, 0.19), (1.3984, 13.04, -0.7104, 0.153), (2.2496, 13.48, -1.3632, 0.113), (3.04, 14.46, -1.92, 0.081))
    p.dab("needle-plate-e3", "pl-e3", "blue", 4, (3.04, 14.91, -1.92), (2.88, 0.96, 1.97))
    p.dab("upper-spray-e3", "pl-e3", "sun", 5, (3.45, 15.48, -1.75), (1.584, 0.48, 1.2411))
    p.branch("upturned-arm-w1", "limb-w1", "orange", 2, (-0.08, 14.2, 0, 0.19), (-1.3524, 14.54, -0.6993, 0.153), (-2.1756, 15.95, -1.3419, 0.113), (-2.94, 16.93, -1.89, 0.081))
    p.dab("needle-plate-w1", "pl-w1", "green", 4, (-2.94, 17.38, -1.89), (3.01, 1.18, 2.03))
    p.dab("upper-spray-w1", "pl-w1", "sun", 5, (-2.53, 17.95, -1.72), (1.6555, 0.48, 1.2789))
    p.branch("upturned-arm-e1", "limb-e1", "orange", 2, (-0.08, 15.2, 0, 0.19), (1.4398, 15.54, 0.7363, 0.153), (2.3162, 17, 1.4129, 0.113), (3.13, 17.98, 1.99, 0.081))
    p.dab("needle-plate-e1", "pl-e1", "sun", 4, (3.13, 18.43, 1.99), (2.97, 1.07, 1.94))
    p.branch("upturned-arm-w2", "limb-w2", "orange", 2, (-0.08, 16.79, 0, 0.19), (-0.6532, 17.13, 0.629, 0.153), (-1.0508, 18.15, 1.207, 0.113), (-1.42, 19.13, 1.7, 0.081))
    p.dab("needle-plate-w2", "pl-w2", "sun", 4, (-1.42, 19.58, 1.7), (2.71, 1.06, 1.93))
    p.dab("upper-spray-w2", "pl-w2", "sun", 5, (-1.01, 20.15, 1.87), (1.4905, 0.48, 1.2159))
    p.branch("upturned-arm-e2", "limb-e2", "orange", 2, (-0.08, 17.8, 0, 0.19), (0.7406, 18.14, -0.7326, 0.153), (1.1914, 19.03, -1.4058, 0.113), (1.61, 20.01, -1.98, 0.081))
    p.dab("needle-plate-e2", "pl-e2", "green", 4, (1.61, 20.46, -1.98), (2.66, 1.01, 1.8))
    p.dab("flat-summit", "pl-top", "sun", 5, (-0.13, 21.32, 0.08), (2.77, 0.87, 2.12))


def scale100(p):
    p.cloud("grey-bole", "trunk-1", "grey", 1, (-0.04, 0, 0, 0.53, 0.47), (0.025, 0.61, 0, 0.33, 0.31), (0, 5.61, 0.01, 0.256, 0.242), (0, 8.07, 0, 0.214, 0.205))
    p.cloud("orange-bole", "trunk-2", "orange", 2, (0, 7.36, 0, 0.241, 0.237), (-0.045, 11.72, 0.018, 0.214, 0.207), (-0.1, 13.42, 0, 0.193, 0.182), (-0.068, 17.64, 0, 0.152, 0.146), (-0.09, 20.44, 0, 0.074, 0.068))
    p.branch("dead-stub-w", "stub-w", "grey", 2, (0, 5.61, 0, 0.139), (-0.3657, 5.8, 0.071, 0.091), (-0.53, 5.93, 0.1, 0.049))
    p.branch("dead-stub-e", "stub-e", "grey", 2, (0, 6.6, 0, 0.139), (0.3933, 6.79, -0.0639, 0.091), (0.57, 6.92, -0.09, 0.049))
    p.cloud("bark-plate", "trunk-1", "plate", 3, (0.064, 1.02, 0.291, 0.07, 0.033), (0.09, 2.11, 0.26, 0.061, 0.022), (0.041, 2.74, 0.244, 0.041, 0.018))
    p.branch("upturned-arm-w3", "limb-w3", "orange", 2, (-0.08, 11.91, 0, 0.19), (-1.2466, 12.25, 0.6068, 0.153), (-2.0054, 12.5, 1.1644, 0.113), (-2.71, 13.48, 1.64, 0.081))
    p.dab("needle-plate-w3", "pl-w3", "green", 4, (-2.71, 13.93, 1.64), (2.77, 0.91, 1.94))
    p.branch("upturned-arm-e3", "limb-e3", "orange", 2, (-0.08, 12.7, 0, 0.19), (1.3984, 13.04, -0.7104, 0.153), (2.2496, 13.48, -1.3632, 0.113), (3.04, 14.46, -1.92, 0.081))
    p.dab("needle-plate-e3", "pl-e3", "blue", 4, (3.04, 14.91, -1.92), (2.92, 0.96, 1.97))
    p.dab("upper-spray-e3", "pl-e3", "sun", 5, (3.45, 15.48, -1.75), (1.584, 0.48, 1.2411))
    p.branch("upturned-arm-w1", "limb-w1", "orange", 2, (-0.08, 14.2, 0, 0.19), (-1.3524, 14.54, -0.6993, 0.153), (-2.1756, 15.95, -1.3419, 0.113), (-2.94, 16.93, -1.89, 0.081))
    p.dab("needle-plate-w1", "pl-w1", "green", 4, (-2.94, 17.38, -1.89), (3.05, 1.18, 2.03))
    p.dab("upper-spray-w1", "pl-w1", "sun", 5, (-2.53, 17.95, -1.72), (1.6555, 0.48, 1.2789))
    p.branch("upturned-arm-e1", "limb-e1", "orange", 2, (-0.08, 15.2, 0, 0.19), (1.4398, 15.54, 0.7363, 0.153), (2.3162, 17, 1.4129, 0.113), (3.13, 17.98, 1.99, 0.081))
    p.dab("needle-plate-e1", "pl-e1", "sun", 4, (3.13, 18.43, 1.99), (3.01, 1.07, 1.94))
    p.branch("upturned-arm-w2", "limb-w2", "orange", 2, (-0.08, 16.79, 0, 0.19), (-0.6532, 17.13, 0.629, 0.153), (-1.0508, 18.15, 1.207, 0.113), (-1.42, 19.13, 1.7, 0.081))
    p.dab("needle-plate-w2", "pl-w2", "sun", 4, (-1.42, 19.58, 1.7), (2.75, 1.06, 1.93))
    p.dab("upper-spray-w2", "pl-w2", "sun", 5, (-1.01, 20.15, 1.87), (1.4905, 0.48, 1.2159))
    p.branch("upturned-arm-e2", "limb-e2", "orange", 2, (-0.08, 17.8, 0, 0.19), (0.7406, 18.14, -0.7326, 0.153), (1.1914, 19.03, -1.4058, 0.113), (1.61, 20.01, -1.98, 0.081))
    p.dab("needle-plate-e2", "pl-e2", "green", 4, (1.61, 20.46, -1.98), (2.7, 1.01, 1.8))
    p.dab("flat-summit", "pl-top", "sun", 5, (-0.13, 21.32, 0.08), (2.77, 0.87, 2.12))


def scale200(p):
    p.cloud("grey-bole", "trunk-1", "grey", 1, (-0.04, 0, 0, 0.57, 0.47), (0.025, 0.61, 0, 0.33, 0.31), (0, 5.61, 0.01, 0.256, 0.242), (0, 8.07, 0, 0.214, 0.205))
    p.cloud("orange-bole", "trunk-2", "orange", 2, (0, 7.36, 0, 0.241, 0.237), (-0.045, 11.72, 0.018, 0.214, 0.207), (-0.1, 13.42, 0, 0.193, 0.182), (-0.068, 17.64, 0, 0.152, 0.146), (-0.09, 20.44, 0, 0.074, 0.068))
    p.branch("dead-stub-w", "stub-w", "grey", 2, (0, 5.61, 0, 0.139), (-0.3657, 5.8, 0.071, 0.091), (-0.53, 5.93, 0.1, 0.049))
    p.branch("dead-stub-e", "stub-e", "grey", 2, (0, 6.6, 0, 0.139), (0.3933, 6.79, -0.0639, 0.091), (0.57, 6.92, -0.09, 0.049))
    p.branch("upturned-arm-w3", "limb-w3", "orange", 2, (-0.08, 11.91, 0, 0.19), (-1.2466, 12.25, 0.6068, 0.153), (-2.0054, 12.5, 1.1644, 0.113), (-2.71, 13.48, 1.64, 0.081))
    p.dab("needle-plate-w3", "pl-w3", "green", 4, (-2.71, 13.93, 1.64), (2.82, 0.91, 1.94))
    p.branch("upturned-arm-e3", "limb-e3", "orange", 2, (-0.08, 12.7, 0, 0.19), (1.3984, 13.04, -0.7104, 0.153), (2.2496, 13.48, -1.3632, 0.113), (3.04, 14.46, -1.92, 0.081))
    p.dab("needle-plate-e3", "pl-e3", "blue", 4, (3.04, 14.91, -1.92), (2.97, 0.96, 1.97))
    p.dab("upper-spray-e3", "pl-e3", "sun", 5, (3.45, 15.48, -1.75), (1.584, 0.48, 1.2411))
    p.branch("upturned-arm-w1", "limb-w1", "orange", 2, (-0.08, 14.2, 0, 0.19), (-1.3524, 14.54, -0.6993, 0.153), (-2.1756, 15.95, -1.3419, 0.113), (-2.94, 16.93, -1.89, 0.081))
    p.dab("needle-plate-w1", "pl-w1", "green", 4, (-2.94, 17.38, -1.89), (3.1, 1.18, 2.03))
    p.dab("upper-spray-w1", "pl-w1", "sun", 5, (-2.53, 17.95, -1.72), (1.6555, 0.48, 1.2789))
    p.branch("upturned-arm-e1", "limb-e1", "orange", 2, (-0.08, 15.2, 0, 0.19), (1.4398, 15.54, 0.7363, 0.153), (2.3162, 17, 1.4129, 0.113), (3.13, 17.98, 1.99, 0.081))
    p.dab("needle-plate-e1", "pl-e1", "sun", 4, (3.13, 18.43, 1.99), (3.06, 1.07, 1.94))
    p.branch("upturned-arm-w2", "limb-w2", "orange", 2, (-0.08, 16.79, 0, 0.19), (-0.6532, 17.13, 0.629, 0.153), (-1.0508, 18.15, 1.207, 0.113), (-1.42, 19.13, 1.7, 0.081))
    p.dab("needle-plate-w2", "pl-w2", "sun", 4, (-1.42, 19.58, 1.7), (2.8, 1.06, 1.93))
    p.dab("upper-spray-w2", "pl-w2", "sun", 5, (-1.01, 20.15, 1.87), (1.4905, 0.48, 1.2159))
    p.branch("upturned-arm-e2", "limb-e2", "orange", 2, (-0.08, 17.8, 0, 0.19), (0.7406, 18.14, -0.7326, 0.153), (1.1914, 19.03, -1.4058, 0.113), (1.61, 20.01, -1.98, 0.081))
    p.dab("needle-plate-e2", "pl-e2", "green", 4, (1.61, 20.46, -1.98), (2.75, 1.01, 1.8))
    p.dab("flat-summit", "pl-top", "sun", 5, (-0.13, 21.32, 0.08), (2.77, 0.87, 2.12))


def scale500(p):
    p.cloud("grey-bole", "trunk-1", "grey", 1, (-0.04, 0, 0, 0.61, 0.47), (0.025, 0.61, 0, 0.33, 0.31), (0, 5.61, 0.01, 0.256, 0.242), (0, 8.07, 0, 0.214, 0.205))
    p.cloud("orange-bole", "trunk-2", "orange", 2, (0, 7.36, 0, 0.241, 0.237), (-0.045, 11.72, 0.018, 0.214, 0.207), (-0.1, 13.42, 0, 0.193, 0.182), (-0.068, 17.64, 0, 0.152, 0.146), (-0.09, 20.44, 0, 0.074, 0.068))
    p.branch("dead-stub-w", "stub-w", "grey", 2, (0, 5.61, 0, 0.139), (-0.3657, 5.8, 0.071, 0.091), (-0.53, 5.93, 0.1, 0.049))
    p.branch("dead-stub-e", "stub-e", "grey", 2, (0, 6.6, 0, 0.139), (0.3933, 6.79, -0.0639, 0.091), (0.57, 6.92, -0.09, 0.049))
    p.branch("upturned-arm-w3", "limb-w3", "orange", 2, (-0.08, 11.91, 0, 0.19), (-1.2466, 12.25, 0.6068, 0.153), (-2.0054, 12.5, 1.1644, 0.113), (-2.71, 13.48, 1.64, 0.081))
    p.dab("needle-plate-w3", "pl-w3", "green", 4, (-2.71, 13.93, 1.64), (2.86, 0.91, 1.94))
    p.branch("upturned-arm-e3", "limb-e3", "orange", 2, (-0.08, 12.7, 0, 0.19), (1.3984, 13.04, -0.7104, 0.153), (2.2496, 13.48, -1.3632, 0.113), (3.04, 14.46, -1.92, 0.081))
    p.dab("needle-plate-e3", "pl-e3", "blue", 4, (3.04, 14.91, -1.92), (3.01, 0.96, 1.97))
    p.branch("upturned-arm-w1", "limb-w1", "orange", 2, (-0.08, 14.2, 0, 0.19), (-1.3524, 14.54, -0.6993, 0.153), (-2.1756, 15.95, -1.3419, 0.113), (-2.94, 16.93, -1.89, 0.081))
    p.dab("needle-plate-w1", "pl-w1", "green", 4, (-2.94, 17.38, -1.89), (3.14, 1.18, 2.03))
    p.branch("upturned-arm-e1", "limb-e1", "orange", 2, (-0.08, 15.2, 0, 0.19), (1.4398, 15.54, 0.7363, 0.153), (2.3162, 17, 1.4129, 0.113), (3.13, 17.98, 1.99, 0.081))
    p.dab("needle-plate-e1", "pl-e1", "sun", 4, (3.13, 18.43, 1.99), (3.1, 1.07, 1.94))
    p.branch("upturned-arm-w2", "limb-w2", "orange", 2, (-0.08, 16.79, 0, 0.19), (-0.6532, 17.13, 0.629, 0.153), (-1.0508, 18.15, 1.207, 0.113), (-1.42, 19.13, 1.7, 0.081))
    p.dab("needle-plate-w2", "pl-w2", "sun", 4, (-1.42, 19.58, 1.7), (2.84, 1.06, 1.93))
    p.branch("upturned-arm-e2", "limb-e2", "orange", 2, (-0.08, 17.8, 0, 0.19), (0.7406, 18.14, -0.7326, 0.153), (1.1914, 19.03, -1.4058, 0.113), (1.61, 20.01, -1.98, 0.081))
    p.dab("needle-plate-e2", "pl-e2", "green", 4, (1.61, 20.46, -1.98), (2.79, 1.01, 1.8))
    p.dab("flat-summit", "pl-top", "sun", 5, (-0.13, 21.32, 0.08), (2.77, 0.87, 2.12))


draw("scots-pine", "root-plate", PALETTE, [["An orange upper trunk carries loose horizontal needle plates","Ein orangefarbener Oberstamm trägt lockere waagerechte Nadelplatten"],["The long bare lower bole leaves the crown high and open","Der lange kahle Unterstamm hebt die lichte Krone hoch"]], [
    (50, scale50, [0,0,4.38,2.77,0.028], ["Lower stubs punctuate the plated bark","Untere Aststummel gliedern die Plattenborke"], ["Individual needles and bark scales dissolve in the washes","Einzelne Nadeln und Borkenschuppen gehen in den Lasuren auf"]),
    (100, scale100, [0,0,4.38,2.77,0.028], ["The branches carry flattened upper sprays","Die Äste tragen flache obere Nadelschirme"], ["Individual needles and bark scales dissolve in the washes","Einzelne Nadeln und Borkenschuppen gehen in den Lasuren auf"]),
    (200, scale200, [0,0,4.38,2.77,0.028], ["Orange bark rises above the darker lower stem","Orange Rinde erhebt sich über dem dunklen Unterstamm"], ["Individual needles and bark scales dissolve in the washes","Einzelne Nadeln und Borkenschuppen gehen in den Lasuren auf"]),
    (500, scale500, [0,0,4.38,2.77,0.028], ["Dark plates enclose the flat summit","Dunkle Nadelplatten umschließen den flachen Wipfel"], ["Individual needles and bark scales dissolve in the washes","Einzelne Nadeln und Borkenschuppen gehen in den Lasuren auf"]),
])
