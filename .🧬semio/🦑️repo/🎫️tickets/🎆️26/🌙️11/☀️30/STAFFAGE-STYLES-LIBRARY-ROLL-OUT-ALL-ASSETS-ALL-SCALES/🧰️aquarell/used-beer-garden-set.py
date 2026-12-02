"""🎨 Two folding benches flank a long grey beer table"""
from garden import draw

PALETTE = {
    "aged": ("spruce-weathered", "neutral-tint", .73),
    "fresh": ("spruce-fresh", "yellow-ochre-pale", .84),
    "green": ("steel-painted", "sap-green", .79),
    "rust": ("steel-rusted", "burnt-sienna-pale", .88),
    "pin": ("steel-galvanised", "shadow-blue", .78),
}


def scale50(p):
    p.cloud("table-top", "table", "aged", 6, (0, 0.739, 0, 0.25, 1.099, 20), (0, 0.77, 0, 0.25, 1.1, 20))
    p.branch("table-leg-ra", "table-trestle-r", "green", 3, (-0.157, 0.721, -0.8, 0.013), (-0.17, 0.4312, -0.8, 0.013), (-0.193, 0.027, -0.8, 0.013))
    p.branch("table-leg-rb", "table-trestle-r", "green", 3, (0.157, 0.721, -0.8, 0.013), (0.17, 0.4312, -0.8, 0.013), (0.193, 0.027, -0.8, 0.013))
    p.branch("table-foot-r", "table-trestle-r", "rust", 3, (-0.202, 0.011, -0.8, 0.011), (0, 0.012, -0.8, 0.012), (0.203, 0.011, -0.8, 0.011))
    p.blade("table-locking-brace-r", "table-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.branch("table-leg-la", "table-trestle-l", "green", 3, (-0.157, 0.721, 0.8, 0.013), (-0.17, 0.4312, 0.8, 0.013), (-0.193, 0.027, 0.8, 0.013))
    p.branch("table-leg-lb", "table-trestle-l", "green", 3, (0.157, 0.721, 0.8, 0.013), (0.17, 0.4312, 0.8, 0.013), (0.193, 0.027, 0.8, 0.013))
    p.branch("table-foot-l", "table-trestle-l", "rust", 3, (-0.202, 0.011, 0.8, 0.011), (0, 0.026, 0.8, 0.012), (0.203, 0.011, 0.8, 0.011))
    p.blade("table-locking-brace-l", "table-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.cloud("bench-front-top", "bench-front", "fresh", 6, (0.43, 0.459, 0, 0.125, 1.099, 20), (0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-front-leg-ra", "bench-front-trestle-r", "green", 3, (0.372, 0.441, -0.85, 0.013), (0.359, 0.2744, -0.85, 0.013), (0.336, 0.027, -0.85, 0.013))
    p.branch("bench-front-leg-rb", "bench-front-trestle-r", "green", 3, (0.488, 0.441, -0.85, 0.013), (0.501, 0.2744, -0.85, 0.013), (0.524, 0.027, -0.85, 0.013))
    p.branch("bench-front-foot-r", "bench-front-trestle-r", "rust", 3, (0.327, 0.011, -0.85, 0.011), (0.43, 0.012, -0.85, 0.012), (0.534, 0.011, -0.85, 0.011))
    p.blade("bench-front-locking-brace-r", "bench-front-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-front-leg-la", "bench-front-trestle-l", "green", 3, (0.372, 0.441, 0.85, 0.013), (0.359, 0.2744, 0.85, 0.013), (0.336, 0.027, 0.85, 0.013))
    p.branch("bench-front-leg-lb", "bench-front-trestle-l", "green", 3, (0.488, 0.441, 0.85, 0.013), (0.501, 0.2744, 0.85, 0.013), (0.524, 0.027, 0.85, 0.013))
    p.branch("bench-front-foot-l", "bench-front-trestle-l", "rust", 3, (0.327, 0.011, 0.85, 0.011), (0.43, 0.012, 0.85, 0.012), (0.534, 0.011, 0.85, 0.011))
    p.blade("bench-front-locking-brace-l", "bench-front-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.cloud("bench-rear-top", "bench-rear", "aged", 6, (-0.43, 0.459, 0, 0.125, 1.099, 20), (-0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-rear-leg-ra", "bench-rear-trestle-r", "green", 3, (-0.488, 0.441, -0.85, 0.013), (-0.501, 0.2744, -0.85, 0.013), (-0.524, 0.027, -0.85, 0.013))
    p.branch("bench-rear-leg-rb", "bench-rear-trestle-r", "green", 3, (-0.372, 0.441, -0.85, 0.013), (-0.359, 0.2744, -0.85, 0.013), (-0.336, 0.027, -0.85, 0.013))
    p.branch("bench-rear-foot-r", "bench-rear-trestle-r", "rust", 3, (-0.533, 0.011, -0.85, 0.011), (-0.43, 0.012, -0.85, 0.012), (-0.326, 0.011, -0.85, 0.011))
    p.blade("bench-rear-locking-brace-r", "bench-rear-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-rear-leg-la", "bench-rear-trestle-l", "green", 3, (-0.488, 0.441, 0.85, 0.013), (-0.501, 0.2744, 0.85, 0.013), (-0.524, 0.027, 0.85, 0.013))
    p.branch("bench-rear-leg-lb", "bench-rear-trestle-l", "green", 3, (-0.372, 0.441, 0.85, 0.013), (-0.359, 0.2744, 0.85, 0.013), (-0.336, 0.027, 0.85, 0.013))
    p.branch("bench-rear-foot-l", "bench-rear-trestle-l", "rust", 3, (-0.533, 0.011, 0.85, 0.011), (-0.43, 0.012, 0.85, 0.012), (-0.326, 0.011, 0.85, 0.011))
    p.blade("bench-rear-locking-brace-l", "bench-rear-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("beer-glass-ring", "table", "rust", 7, (0.079, 0.77, -0.32, 0.004), (0.116, 0.77, -0.307, 0.004), (0.129, 0.77, -0.268, 0.004), (0.106, 0.77, -0.236, 0.004), (0.07, 0.77, -0.242, 0.004), (0.056, 0.77, -0.281, 0.004), (0.079, 0.77, -0.32, 0.004))
    p.branch("longitudinal-check", "bench-rear", "rust", 7, (-0.421, 0.49, 0.34, 0.003), (-0.432, 0.49, 0.48, 0.003), (-0.425, 0.49, 0.63, 0.003))


def scale100(p):
    p.cloud("table-top", "table", "aged", 6, (0, 0.739, 0, 0.25, 1.099, 20), (0, 0.77, 0, 0.25, 1.1, 20))
    p.branch("table-leg-ra", "table-trestle-r", "green", 3, (-0.157, 0.721, -0.8, 0.013), (-0.17, 0.4312, -0.8, 0.013), (-0.193, 0.027, -0.8, 0.013))
    p.branch("table-leg-rb", "table-trestle-r", "green", 3, (0.157, 0.721, -0.8, 0.013), (0.17, 0.4312, -0.8, 0.013), (0.193, 0.027, -0.8, 0.013))
    p.branch("table-foot-r", "table-trestle-r", "rust", 3, (-0.202, 0.011, -0.8, 0.011), (0, 0.012, -0.8, 0.012), (0.203, 0.011, -0.8, 0.011))
    p.blade("table-locking-brace-r", "table-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.branch("table-leg-la", "table-trestle-l", "green", 3, (-0.157, 0.721, 0.8, 0.013), (-0.17, 0.4312, 0.8, 0.013), (-0.193, 0.027, 0.8, 0.013))
    p.branch("table-leg-lb", "table-trestle-l", "green", 3, (0.157, 0.721, 0.8, 0.013), (0.17, 0.4312, 0.8, 0.013), (0.193, 0.027, 0.8, 0.013))
    p.branch("table-foot-l", "table-trestle-l", "rust", 3, (-0.202, 0.011, 0.8, 0.011), (0, 0.026, 0.8, 0.012), (0.203, 0.011, 0.8, 0.011))
    p.blade("table-locking-brace-l", "table-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.cloud("bench-front-top", "bench-front", "fresh", 6, (0.43, 0.459, 0, 0.125, 1.099, 20), (0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-front-leg-ra", "bench-front-trestle-r", "green", 3, (0.372, 0.441, -0.85, 0.013), (0.359, 0.2744, -0.85, 0.013), (0.336, 0.027, -0.85, 0.013))
    p.branch("bench-front-leg-rb", "bench-front-trestle-r", "green", 3, (0.488, 0.441, -0.85, 0.013), (0.501, 0.2744, -0.85, 0.013), (0.524, 0.027, -0.85, 0.013))
    p.branch("bench-front-foot-r", "bench-front-trestle-r", "rust", 3, (0.327, 0.011, -0.85, 0.011), (0.43, 0.012, -0.85, 0.012), (0.534, 0.011, -0.85, 0.011))
    p.blade("bench-front-locking-brace-r", "bench-front-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-front-leg-la", "bench-front-trestle-l", "green", 3, (0.372, 0.441, 0.85, 0.013), (0.359, 0.2744, 0.85, 0.013), (0.336, 0.027, 0.85, 0.013))
    p.branch("bench-front-leg-lb", "bench-front-trestle-l", "green", 3, (0.488, 0.441, 0.85, 0.013), (0.501, 0.2744, 0.85, 0.013), (0.524, 0.027, 0.85, 0.013))
    p.branch("bench-front-foot-l", "bench-front-trestle-l", "rust", 3, (0.327, 0.011, 0.85, 0.011), (0.43, 0.012, 0.85, 0.012), (0.534, 0.011, 0.85, 0.011))
    p.blade("bench-front-locking-brace-l", "bench-front-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.cloud("bench-rear-top", "bench-rear", "aged", 6, (-0.43, 0.459, 0, 0.125, 1.099, 20), (-0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-rear-leg-ra", "bench-rear-trestle-r", "green", 3, (-0.488, 0.441, -0.85, 0.013), (-0.501, 0.2744, -0.85, 0.013), (-0.524, 0.027, -0.85, 0.013))
    p.branch("bench-rear-leg-rb", "bench-rear-trestle-r", "green", 3, (-0.372, 0.441, -0.85, 0.013), (-0.359, 0.2744, -0.85, 0.013), (-0.336, 0.027, -0.85, 0.013))
    p.branch("bench-rear-foot-r", "bench-rear-trestle-r", "rust", 3, (-0.533, 0.011, -0.85, 0.011), (-0.43, 0.012, -0.85, 0.012), (-0.326, 0.011, -0.85, 0.011))
    p.blade("bench-rear-locking-brace-r", "bench-rear-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-rear-leg-la", "bench-rear-trestle-l", "green", 3, (-0.488, 0.441, 0.85, 0.013), (-0.501, 0.2744, 0.85, 0.013), (-0.524, 0.027, 0.85, 0.013))
    p.branch("bench-rear-leg-lb", "bench-rear-trestle-l", "green", 3, (-0.372, 0.441, 0.85, 0.013), (-0.359, 0.2744, 0.85, 0.013), (-0.336, 0.027, 0.85, 0.013))
    p.branch("bench-rear-foot-l", "bench-rear-trestle-l", "rust", 3, (-0.533, 0.011, 0.85, 0.011), (-0.43, 0.012, 0.85, 0.012), (-0.326, 0.011, 0.85, 0.011))
    p.blade("bench-rear-locking-brace-l", "bench-rear-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("beer-glass-ring", "table", "rust", 7, (0.079, 0.77, -0.32, 0.004), (0.116, 0.77, -0.307, 0.004), (0.129, 0.77, -0.268, 0.004), (0.106, 0.77, -0.236, 0.004), (0.07, 0.77, -0.242, 0.004), (0.056, 0.77, -0.281, 0.004), (0.079, 0.77, -0.32, 0.004))


def scale200(p):
    p.cloud("table-top", "table", "aged", 6, (0, 0.739, 0, 0.25, 1.099, 20), (0, 0.77, 0, 0.25, 1.1, 20))
    p.branch("table-leg-ra", "table-trestle-r", "green", 3, (-0.157, 0.721, -0.8, 0.013), (-0.17, 0.4312, -0.8, 0.013), (-0.193, 0.027, -0.8, 0.013))
    p.branch("table-leg-rb", "table-trestle-r", "green", 3, (0.157, 0.721, -0.8, 0.013), (0.17, 0.4312, -0.8, 0.013), (0.193, 0.027, -0.8, 0.013))
    p.branch("table-foot-r", "table-trestle-r", "rust", 3, (-0.202, 0.011, -0.8, 0.011), (0, 0.012, -0.8, 0.012), (0.203, 0.011, -0.8, 0.011))
    p.blade("table-locking-brace-r", "table-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.branch("table-leg-la", "table-trestle-l", "green", 3, (-0.157, 0.721, 0.8, 0.013), (-0.17, 0.4312, 0.8, 0.013), (-0.193, 0.027, 0.8, 0.013))
    p.branch("table-leg-lb", "table-trestle-l", "green", 3, (0.157, 0.721, 0.8, 0.013), (0.17, 0.4312, 0.8, 0.013), (0.193, 0.027, 0.8, 0.013))
    p.branch("table-foot-l", "table-trestle-l", "rust", 3, (-0.202, 0.011, 0.8, 0.011), (0, 0.026, 0.8, 0.012), (0.203, 0.011, 0.8, 0.011))
    p.blade("table-locking-brace-l", "table-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.cloud("bench-front-top", "bench-front", "fresh", 6, (0.43, 0.459, 0, 0.125, 1.099, 20), (0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-front-leg-ra", "bench-front-trestle-r", "green", 3, (0.372, 0.441, -0.85, 0.013), (0.359, 0.2744, -0.85, 0.013), (0.336, 0.027, -0.85, 0.013))
    p.branch("bench-front-leg-rb", "bench-front-trestle-r", "green", 3, (0.488, 0.441, -0.85, 0.013), (0.501, 0.2744, -0.85, 0.013), (0.524, 0.027, -0.85, 0.013))
    p.branch("bench-front-foot-r", "bench-front-trestle-r", "rust", 3, (0.327, 0.011, -0.85, 0.011), (0.43, 0.012, -0.85, 0.012), (0.534, 0.011, -0.85, 0.011))
    p.blade("bench-front-locking-brace-r", "bench-front-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-front-leg-la", "bench-front-trestle-l", "green", 3, (0.372, 0.441, 0.85, 0.013), (0.359, 0.2744, 0.85, 0.013), (0.336, 0.027, 0.85, 0.013))
    p.branch("bench-front-leg-lb", "bench-front-trestle-l", "green", 3, (0.488, 0.441, 0.85, 0.013), (0.501, 0.2744, 0.85, 0.013), (0.524, 0.027, 0.85, 0.013))
    p.branch("bench-front-foot-l", "bench-front-trestle-l", "rust", 3, (0.327, 0.011, 0.85, 0.011), (0.43, 0.012, 0.85, 0.012), (0.534, 0.011, 0.85, 0.011))
    p.blade("bench-front-locking-brace-l", "bench-front-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.cloud("bench-rear-top", "bench-rear", "aged", 6, (-0.43, 0.459, 0, 0.125, 1.099, 20), (-0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-rear-leg-ra", "bench-rear-trestle-r", "green", 3, (-0.488, 0.441, -0.85, 0.013), (-0.501, 0.2744, -0.85, 0.013), (-0.524, 0.027, -0.85, 0.013))
    p.branch("bench-rear-leg-rb", "bench-rear-trestle-r", "green", 3, (-0.372, 0.441, -0.85, 0.013), (-0.359, 0.2744, -0.85, 0.013), (-0.336, 0.027, -0.85, 0.013))
    p.branch("bench-rear-foot-r", "bench-rear-trestle-r", "rust", 3, (-0.533, 0.011, -0.85, 0.011), (-0.43, 0.012, -0.85, 0.012), (-0.326, 0.011, -0.85, 0.011))
    p.blade("bench-rear-locking-brace-r", "bench-rear-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-rear-leg-la", "bench-rear-trestle-l", "green", 3, (-0.488, 0.441, 0.85, 0.013), (-0.501, 0.2744, 0.85, 0.013), (-0.524, 0.027, 0.85, 0.013))
    p.branch("bench-rear-leg-lb", "bench-rear-trestle-l", "green", 3, (-0.372, 0.441, 0.85, 0.013), (-0.359, 0.2744, 0.85, 0.013), (-0.336, 0.027, 0.85, 0.013))
    p.branch("bench-rear-foot-l", "bench-rear-trestle-l", "rust", 3, (-0.533, 0.011, 0.85, 0.011), (-0.43, 0.012, 0.85, 0.012), (-0.326, 0.011, 0.85, 0.011))
    p.blade("bench-rear-locking-brace-l", "bench-rear-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))


def scale500(p):
    p.cloud("table-top", "table", "aged", 6, (0, 0.739, 0, 0.25, 1.099, 20), (0, 0.77, 0, 0.25, 1.1, 20))
    p.branch("table-leg-ra", "table-trestle-r", "green", 3, (-0.157, 0.721, -0.8, 0.013), (-0.17, 0.4312, -0.8, 0.013), (-0.193, 0.027, -0.8, 0.013))
    p.branch("table-leg-rb", "table-trestle-r", "green", 3, (0.157, 0.721, -0.8, 0.013), (0.17, 0.4312, -0.8, 0.013), (0.193, 0.027, -0.8, 0.013))
    p.branch("table-foot-r", "table-trestle-r", "rust", 3, (-0.202, 0.011, -0.8, 0.011), (0, 0.012, -0.8, 0.012), (0.203, 0.011, -0.8, 0.011))
    p.blade("table-locking-brace-r", "table-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.branch("table-leg-la", "table-trestle-l", "green", 3, (-0.157, 0.721, 0.8, 0.013), (-0.17, 0.4312, 0.8, 0.013), (-0.193, 0.027, 0.8, 0.013))
    p.branch("table-leg-lb", "table-trestle-l", "green", 3, (0.157, 0.721, 0.8, 0.013), (0.17, 0.4312, 0.8, 0.013), (0.193, 0.027, 0.8, 0.013))
    p.branch("table-foot-l", "table-trestle-l", "rust", 3, (-0.202, 0.011, 0.8, 0.011), (0, 0.026, 0.8, 0.012), (0.203, 0.011, 0.8, 0.011))
    p.blade("table-locking-brace-l", "table-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.729, 0, 0.007, 0.008), (0.744, 0, 0.006, 0.007))
    p.cloud("bench-front-top", "bench-front", "fresh", 6, (0.43, 0.459, 0, 0.125, 1.099, 20), (0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-front-leg-ra", "bench-front-trestle-r", "green", 3, (0.372, 0.441, -0.85, 0.013), (0.359, 0.2744, -0.85, 0.013), (0.336, 0.027, -0.85, 0.013))
    p.branch("bench-front-leg-rb", "bench-front-trestle-r", "green", 3, (0.488, 0.441, -0.85, 0.013), (0.501, 0.2744, -0.85, 0.013), (0.524, 0.027, -0.85, 0.013))
    p.branch("bench-front-foot-r", "bench-front-trestle-r", "rust", 3, (0.327, 0.011, -0.85, 0.011), (0.43, 0.012, -0.85, 0.012), (0.534, 0.011, -0.85, 0.011))
    p.blade("bench-front-locking-brace-r", "bench-front-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-front-leg-la", "bench-front-trestle-l", "green", 3, (0.372, 0.441, 0.85, 0.013), (0.359, 0.2744, 0.85, 0.013), (0.336, 0.027, 0.85, 0.013))
    p.branch("bench-front-leg-lb", "bench-front-trestle-l", "green", 3, (0.488, 0.441, 0.85, 0.013), (0.501, 0.2744, 0.85, 0.013), (0.524, 0.027, 0.85, 0.013))
    p.branch("bench-front-foot-l", "bench-front-trestle-l", "rust", 3, (0.327, 0.011, 0.85, 0.011), (0.43, 0.012, 0.85, 0.012), (0.534, 0.011, 0.85, 0.011))
    p.blade("bench-front-locking-brace-l", "bench-front-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.cloud("bench-rear-top", "bench-rear", "aged", 6, (-0.43, 0.459, 0, 0.125, 1.099, 20), (-0.43, 0.49, 0, 0.125, 1.1, 20))
    p.branch("bench-rear-leg-ra", "bench-rear-trestle-r", "green", 3, (-0.488, 0.441, -0.85, 0.013), (-0.501, 0.2744, -0.85, 0.013), (-0.524, 0.027, -0.85, 0.013))
    p.branch("bench-rear-leg-rb", "bench-rear-trestle-r", "green", 3, (-0.372, 0.441, -0.85, 0.013), (-0.359, 0.2744, -0.85, 0.013), (-0.336, 0.027, -0.85, 0.013))
    p.branch("bench-rear-foot-r", "bench-rear-trestle-r", "rust", 3, (-0.533, 0.011, -0.85, 0.011), (-0.43, 0.012, -0.85, 0.012), (-0.326, 0.011, -0.85, 0.011))
    p.blade("bench-rear-locking-brace-r", "bench-rear-brace-r", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))
    p.branch("bench-rear-leg-la", "bench-rear-trestle-l", "green", 3, (-0.488, 0.441, 0.85, 0.013), (-0.501, 0.2744, 0.85, 0.013), (-0.524, 0.027, 0.85, 0.013))
    p.branch("bench-rear-leg-lb", "bench-rear-trestle-l", "green", 3, (-0.372, 0.441, 0.85, 0.013), (-0.359, 0.2744, 0.85, 0.013), (-0.336, 0.027, 0.85, 0.013))
    p.branch("bench-rear-foot-l", "bench-rear-trestle-l", "rust", 3, (-0.533, 0.011, 0.85, 0.011), (-0.43, 0.012, 0.85, 0.012), (-0.326, 0.011, 0.85, 0.011))
    p.blade("bench-rear-locking-brace-l", "bench-rear-brace-l", "pin", 4, (0.001, 0, 0.006, 0.007), (0.013, 0, 0.008, 0.009), (0.462, 0, 0.007, 0.008), (0.477, 0, 0.006, 0.007))


draw("🛋️furniture/used-beer-garden-set", "ground", PALETTE, [["Two folding benches flank a long grey beer table","Zwei Klappbänke flankieren einen langen grauen Biertisch"],["One replaced bench shines yellow beside weathered spruce","Eine erneuerte Bank leuchtet gelb neben verwitterter Fichte"]], [
    (50, scale50, [0,0,0.54,1.04,0.004], ["A stain ring and the bowed foot mark years of use","Glasring und verbogener Fuß erzählen von langer Nutzung"], ["Fine checks blend into the weathered grain","Feine Risse gehen in der verwitterten Maserung auf"]),
    (100, scale100, [0,0,0.54,1.04,0.004], ["Three pairs of trestles carry the parallel boards","Drei Bockpaare tragen die parallelen Bretter"], ["Fine checks blend into the weathered grain","Feine Risse gehen in der verwitterten Maserung auf"]),
    (200, scale200, [0,0,0.54,1.04,0.004], ["Dark braces travel with each folding leg","Dunkle Streben folgen jedem Klappbein"], ["Fine checks blend into the weathered grain","Feine Risse gehen in der verwitterten Maserung auf"]),
    (500, scale500, [0,0,0.54,1.04,0.004], ["A golden seat singles out the repair","Ein goldener Sitz kennzeichnet die Reparatur"], ["Fine checks blend into the weathered grain","Feine Risse gehen in der verwitterten Maserung auf"]),
])
