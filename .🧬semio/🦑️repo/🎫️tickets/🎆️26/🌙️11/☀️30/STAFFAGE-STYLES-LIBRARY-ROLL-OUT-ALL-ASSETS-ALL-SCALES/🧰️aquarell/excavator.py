"""🎨 Tracked excavator with a hinged digging bucket."""
from garden import draw

PALETTE = {
    "gold": ("paint-steel", "yellow-ochre", .8),
    "arm": ("paint-steel", "burnt-sienna-pale", .8),
    "track": ("track-steel", "neutral-tint", .8),
    "steel": ("wear-steel", "neutral-tint-pale", .8),
    "cab": ("glass", "ultramarine-pale", .8),
    "rear": ("cast-iron", "yellow-ochre-pale", .8),
    "ram": ("chrome", "shadow-blue", .8),
}


def scale50(p):
    p.cloud("track-l", "undercarriage", "track", 3, (0, 0, 1.13, 1.93, 0.36, 9), (0, 0.31, 1.13, 2.23, 0.36, 9), (0, 0.68, 1.13, 2.2, 0.36, 9), (0, 0.83, 1.13, 1.91, 0.36, 9))
    p.branch("roller-l0", "undercarriage", "steel", 4, (-1.6, 0.42, 1.45, 0.23), (-1.6, 0.42, 1.49, 0.23))
    p.branch("roller-l1", "undercarriage", "steel", 4, (-1.06667, 0.42, 1.45, 0.23), (-1.06667, 0.42, 1.49, 0.23))
    p.branch("roller-l2", "undercarriage", "steel", 4, (-0.53333, 0.42, 1.45, 0.23), (-0.53333, 0.42, 1.49, 0.23))
    p.branch("roller-l3", "undercarriage", "steel", 4, (0, 0.42, 1.45, 0.23), (0, 0.42, 1.49, 0.23))
    p.branch("roller-l4", "undercarriage", "steel", 4, (0.53333, 0.42, 1.45, 0.23), (0.53333, 0.42, 1.49, 0.23))
    p.branch("roller-l5", "undercarriage", "steel", 4, (1.06667, 0.42, 1.45, 0.23), (1.06667, 0.42, 1.49, 0.23))
    p.branch("roller-l6", "undercarriage", "steel", 4, (1.6, 0.42, 1.45, 0.23), (1.6, 0.42, 1.49, 0.23))
    p.cloud("track-r", "undercarriage", "track", 3, (0, 0, -1.13, 1.93, 0.36, 9), (0, 0.31, -1.13, 2.23, 0.36, 9), (0, 0.68, -1.13, 2.2, 0.36, 9), (0, 0.83, -1.13, 1.91, 0.36, 9))
    p.branch("roller-r0", "undercarriage", "steel", 4, (-1.6, 0.42, -1.45, 0.23), (-1.6, 0.42, -1.49, 0.23))
    p.branch("roller-r1", "undercarriage", "steel", 4, (-1.06667, 0.42, -1.45, 0.23), (-1.06667, 0.42, -1.49, 0.23))
    p.branch("roller-r2", "undercarriage", "steel", 4, (-0.53333, 0.42, -1.45, 0.23), (-0.53333, 0.42, -1.49, 0.23))
    p.branch("roller-r3", "undercarriage", "steel", 4, (0, 0.42, -1.45, 0.23), (0, 0.42, -1.49, 0.23))
    p.branch("roller-r4", "undercarriage", "steel", 4, (0.53333, 0.42, -1.45, 0.23), (0.53333, 0.42, -1.49, 0.23))
    p.branch("roller-r5", "undercarriage", "steel", 4, (1.06667, 0.42, -1.45, 0.23), (1.06667, 0.42, -1.49, 0.23))
    p.branch("roller-r6", "undercarriage", "steel", 4, (1.6, 0.42, -1.45, 0.23), (1.6, 0.42, -1.49, 0.23))
    p.cloud("slew", "slew-ring", "track", 4, (0, 0.82, 0, 0.66, 0.66), (0, 1.06, 0, 0.66, 0.66))
    p.cloud("deck", "upper", "gold", 4, (-0.41, 1.06, 0.0075, 1.85, 1.4725, 16), (-0.41, 1.4, 0.0075, 1.85, 1.4725, 16))
    p.cloud("engine", "upper", "gold", 5, (-1.32, 1.36, 0, 0.94, 1.37, 16), (-1.32, 2.3, 0, 0.94, 1.37, 16))
    p.cloud("tail", "counterweight", "rear", 5, (-2.5445, 1.08, 0, 0.2845, 1.37, 16), (-2.5445, 2.25, 0, 0.2845, 1.37, 16))
    p.cloud("cab", "upper", "cab", 5, (0.53, 1.42, 0.895, 0.91, 0.475, 16), (0.53, 2.94, 0.895, 0.91, 0.475, 16))
    p.cloud("roof", "upper", "gold", 6, (0.495, 2.91, 0.895, 0.875, 0.475, 16), (0.495, 3.05, 0.895, 0.875, 0.475, 16))
    p.branch("boom", "boom", "gold", 5, (0.08, 1.8, -0.08, 0.24), (2.3, 3.69, -0.08, 0.35), (5.53, 3.93, -0.08, 0.19))
    p.branch("stick", "stick", "arm", 6, (5.75, 4.7, -0.08, 0.12), (5.52, 3.84, -0.08, 0.22), (6.02, 1, -0.08, 0.15))
    p.branch("boom-cyl", "boom-cyl", "arm", 7, (0.51, 1.2, -0.09, 0.1), (1.56, 2.5, -0.09, 0.1))
    p.branch("boom-rod", "boom-rod", "ram", 7, (1.51, 2.42, -0.09, 0.058), (2.24, 3.4, -0.09, 0.058))
    p.branch("stick-cyl", "stick-cyl", "arm", 7, (2.62, 3.79, -0.09, 0.075), (4.51, 4.39, -0.09, 0.075))
    p.branch("stick-rod", "stick-rod", "ram", 7, (4.42, 4.32, -0.09, 0.044), (5.84, 4.75, -0.09, 0.044))
    p.branch("bucket-cyl", "bucket-cyl", "arm", 7, (6.05, 3.77, -0.09, 0.071), (6.42, 2.31, -0.09, 0.071))
    p.branch("bucket-rod", "bucket-rod", "ram", 7, (6.39, 2.41, -0.09, 0.039), (6.65, 1.45, -0.09, 0.039))
    p.branch("bucket-link", "bucket-link", "arm", 7, (6.63, 1.47, -0.09, 0.056), (6.43, 0.83, -0.09, 0.056))
    p.branch("idler-link", "idler-link", "arm", 7, (6.01, 1.47, -0.09, 0.05), (6.63, 1.47, -0.09, 0.05))
    p.cloud("scoop", "bucket", "steel", 6, (5.7, -0.24, -0.08, 0.43, 0.57, 9), (6.02, 0.04, -0.08, 0.58, 0.6, 8), (6.39, 0.58, -0.08, 0.21, 0.56, 7), (6.38, 1.08, -0.08, 0.13, 0.42, 7))


def scale100(p):
    p.cloud("track-l", "undercarriage", "track", 3, (0, 0, 1.13, 1.93, 0.36, 9), (0, 0.31, 1.13, 2.23, 0.36, 9), (0, 0.68, 1.13, 2.2, 0.36, 9), (0, 0.83, 1.13, 1.91, 0.36, 9))
    p.branch("roller-l0", "undercarriage", "steel", 4, (-1.6, 0.42, 1.45, 0.23), (-1.6, 0.42, 1.49, 0.23))
    p.branch("roller-l1", "undercarriage", "steel", 4, (-0.8, 0.42, 1.45, 0.23), (-0.8, 0.42, 1.49, 0.23))
    p.branch("roller-l2", "undercarriage", "steel", 4, (0, 0.42, 1.45, 0.23), (0, 0.42, 1.49, 0.23))
    p.branch("roller-l3", "undercarriage", "steel", 4, (0.8, 0.42, 1.45, 0.23), (0.8, 0.42, 1.49, 0.23))
    p.branch("roller-l4", "undercarriage", "steel", 4, (1.6, 0.42, 1.45, 0.23), (1.6, 0.42, 1.49, 0.23))
    p.cloud("track-r", "undercarriage", "track", 3, (0, 0, -1.13, 1.93, 0.36, 9), (0, 0.31, -1.13, 2.23, 0.36, 9), (0, 0.68, -1.13, 2.2, 0.36, 9), (0, 0.83, -1.13, 1.91, 0.36, 9))
    p.branch("roller-r0", "undercarriage", "steel", 4, (-1.6, 0.42, -1.45, 0.23), (-1.6, 0.42, -1.49, 0.23))
    p.branch("roller-r1", "undercarriage", "steel", 4, (-0.8, 0.42, -1.45, 0.23), (-0.8, 0.42, -1.49, 0.23))
    p.branch("roller-r2", "undercarriage", "steel", 4, (0, 0.42, -1.45, 0.23), (0, 0.42, -1.49, 0.23))
    p.branch("roller-r3", "undercarriage", "steel", 4, (0.8, 0.42, -1.45, 0.23), (0.8, 0.42, -1.49, 0.23))
    p.branch("roller-r4", "undercarriage", "steel", 4, (1.6, 0.42, -1.45, 0.23), (1.6, 0.42, -1.49, 0.23))
    p.cloud("slew", "slew-ring", "track", 4, (0, 0.82, 0, 0.66, 0.66), (0, 1.06, 0, 0.66, 0.66))
    p.cloud("deck", "upper", "gold", 4, (-0.41, 1.06, 0.0075, 1.85, 1.4725, 16), (-0.41, 1.4, 0.0075, 1.85, 1.4725, 16))
    p.cloud("engine", "upper", "gold", 5, (-1.32, 1.36, 0, 0.94, 1.37, 16), (-1.32, 2.3, 0, 0.94, 1.37, 16))
    p.cloud("tail", "counterweight", "rear", 5, (-2.5445, 1.08, 0, 0.2845, 1.37, 16), (-2.5445, 2.25, 0, 0.2845, 1.37, 16))
    p.cloud("cab", "upper", "cab", 5, (0.53, 1.42, 0.895, 0.91, 0.475, 16), (0.53, 2.94, 0.895, 0.91, 0.475, 16))
    p.cloud("roof", "upper", "gold", 6, (0.495, 2.91, 0.895, 0.875, 0.475, 16), (0.495, 3.05, 0.895, 0.875, 0.475, 16))
    p.branch("boom", "boom", "gold", 5, (0.08, 1.8, -0.08, 0.24), (2.3, 3.69, -0.08, 0.35), (5.53, 3.93, -0.08, 0.19))
    p.branch("stick", "stick", "arm", 6, (5.75, 4.7, -0.08, 0.12), (5.52, 3.84, -0.08, 0.22), (6.02, 1, -0.08, 0.15))
    p.branch("boom-cyl", "boom-cyl", "arm", 7, (0.51, 1.2, -0.09, 0.1), (1.56, 2.5, -0.09, 0.1))
    p.branch("boom-rod", "boom-rod", "ram", 7, (1.51, 2.42, -0.09, 0.058), (2.24, 3.4, -0.09, 0.058))
    p.branch("stick-cyl", "stick-cyl", "arm", 7, (2.62, 3.79, -0.09, 0.075), (4.51, 4.39, -0.09, 0.075))
    p.branch("stick-rod", "stick-rod", "ram", 7, (4.42, 4.32, -0.09, 0.044), (5.84, 4.75, -0.09, 0.044))
    p.branch("bucket-cyl", "bucket-cyl", "arm", 7, (6.05, 3.77, -0.09, 0.071), (6.42, 2.31, -0.09, 0.071))
    p.branch("bucket-rod", "bucket-rod", "ram", 7, (6.39, 2.41, -0.09, 0.039), (6.65, 1.45, -0.09, 0.039))
    p.branch("bucket-link", "bucket-link", "arm", 7, (6.63, 1.47, -0.09, 0.056), (6.43, 0.83, -0.09, 0.056))
    p.branch("idler-link", "idler-link", "arm", 7, (6.01, 1.47, -0.09, 0.05), (6.63, 1.47, -0.09, 0.05))
    p.cloud("scoop", "bucket", "steel", 6, (5.7, -0.24, -0.08, 0.43, 0.57, 9), (6.02, 0.04, -0.08, 0.58, 0.6, 8), (6.39, 0.58, -0.08, 0.21, 0.56, 7), (6.38, 1.08, -0.08, 0.13, 0.42, 7))


def scale200(p):
    p.cloud("track-l", "undercarriage", "track", 3, (0, 0, 1.13, 1.93, 0.36, 9), (0, 0.31, 1.13, 2.23, 0.36, 9), (0, 0.68, 1.13, 2.2, 0.36, 9), (0, 0.83, 1.13, 1.91, 0.36, 9))
    p.branch("roller-l0", "undercarriage", "steel", 4, (-1.6, 0.42, 1.45, 0.23), (-1.6, 0.42, 1.49, 0.23))
    p.branch("roller-l1", "undercarriage", "steel", 4, (-0.53333, 0.42, 1.45, 0.23), (-0.53333, 0.42, 1.49, 0.23))
    p.branch("roller-l2", "undercarriage", "steel", 4, (0.53333, 0.42, 1.45, 0.23), (0.53333, 0.42, 1.49, 0.23))
    p.branch("roller-l3", "undercarriage", "steel", 4, (1.6, 0.42, 1.45, 0.23), (1.6, 0.42, 1.49, 0.23))
    p.cloud("track-r", "undercarriage", "track", 3, (0, 0, -1.13, 1.93, 0.36, 9), (0, 0.31, -1.13, 2.23, 0.36, 9), (0, 0.68, -1.13, 2.2, 0.36, 9), (0, 0.83, -1.13, 1.91, 0.36, 9))
    p.branch("roller-r0", "undercarriage", "steel", 4, (-1.6, 0.42, -1.45, 0.23), (-1.6, 0.42, -1.49, 0.23))
    p.branch("roller-r1", "undercarriage", "steel", 4, (-0.53333, 0.42, -1.45, 0.23), (-0.53333, 0.42, -1.49, 0.23))
    p.branch("roller-r2", "undercarriage", "steel", 4, (0.53333, 0.42, -1.45, 0.23), (0.53333, 0.42, -1.49, 0.23))
    p.branch("roller-r3", "undercarriage", "steel", 4, (1.6, 0.42, -1.45, 0.23), (1.6, 0.42, -1.49, 0.23))
    p.cloud("slew", "slew-ring", "track", 4, (0, 0.82, 0, 0.66, 0.66), (0, 1.06, 0, 0.66, 0.66))
    p.cloud("deck", "upper", "gold", 4, (-0.41, 1.06, 0.0075, 1.85, 1.4725, 16), (-0.41, 1.4, 0.0075, 1.85, 1.4725, 16))
    p.cloud("engine", "upper", "gold", 5, (-1.32, 1.36, 0, 0.94, 1.37, 16), (-1.32, 2.3, 0, 0.94, 1.37, 16))
    p.cloud("tail", "counterweight", "rear", 5, (-2.5445, 1.08, 0, 0.2845, 1.37, 16), (-2.5445, 2.25, 0, 0.2845, 1.37, 16))
    p.cloud("cab", "upper", "cab", 5, (0.53, 1.42, 0.895, 0.91, 0.475, 16), (0.53, 2.94, 0.895, 0.91, 0.475, 16))
    p.cloud("roof", "upper", "gold", 6, (0.495, 2.91, 0.895, 0.875, 0.475, 16), (0.495, 3.05, 0.895, 0.875, 0.475, 16))
    p.branch("boom", "boom", "gold", 5, (0.08, 1.8, -0.08, 0.24), (2.3, 3.69, -0.08, 0.35), (5.53, 3.93, -0.08, 0.19))
    p.branch("stick", "stick", "arm", 6, (5.75, 4.7, -0.08, 0.12), (5.52, 3.84, -0.08, 0.22), (6.02, 1, -0.08, 0.15))
    p.branch("boom-cyl", "boom-cyl", "arm", 7, (0.51, 1.2, -0.09, 0.1), (1.56, 2.5, -0.09, 0.1))
    p.branch("boom-rod", "boom-rod", "ram", 7, (1.51, 2.42, -0.09, 0.058), (2.24, 3.4, -0.09, 0.058))
    p.branch("stick-cyl", "stick-cyl", "arm", 7, (2.62, 3.79, -0.09, 0.075), (4.51, 4.39, -0.09, 0.075))
    p.branch("stick-rod", "stick-rod", "ram", 7, (4.42, 4.32, -0.09, 0.044), (5.84, 4.75, -0.09, 0.044))
    p.branch("bucket-cyl", "bucket-cyl", "arm", 7, (6.05, 3.77, -0.09, 0.071), (6.42, 2.31, -0.09, 0.071))
    p.branch("bucket-rod", "bucket-rod", "ram", 7, (6.39, 2.41, -0.09, 0.039), (6.65, 1.45, -0.09, 0.039))
    p.branch("bucket-link", "bucket-link", "arm", 7, (6.63, 1.47, -0.09, 0.056), (6.43, 0.83, -0.09, 0.056))
    p.branch("idler-link", "idler-link", "arm", 7, (6.01, 1.47, -0.09, 0.05), (6.63, 1.47, -0.09, 0.05))
    p.cloud("scoop", "bucket", "steel", 6, (5.7, -0.24, -0.08, 0.43, 0.57, 9), (6.02, 0.04, -0.08, 0.58, 0.6, 8), (6.39, 0.58, -0.08, 0.21, 0.56, 7), (6.38, 1.08, -0.08, 0.13, 0.42, 7))


def scale500(p):
    p.cloud("track-l", "undercarriage", "track", 3, (0, 0, 1.13, 1.93, 0.36, 9), (0, 0.31, 1.13, 2.23, 0.36, 9), (0, 0.68, 1.13, 2.2, 0.36, 9), (0, 0.83, 1.13, 1.91, 0.36, 9))
    p.branch("roller-l0", "undercarriage", "steel", 4, (-1.6, 0.42, 1.45, 0.23), (-1.6, 0.42, 1.49, 0.23))
    p.branch("roller-l1", "undercarriage", "steel", 4, (0, 0.42, 1.45, 0.23), (0, 0.42, 1.49, 0.23))
    p.branch("roller-l2", "undercarriage", "steel", 4, (1.6, 0.42, 1.45, 0.23), (1.6, 0.42, 1.49, 0.23))
    p.cloud("track-r", "undercarriage", "track", 3, (0, 0, -1.13, 1.93, 0.36, 9), (0, 0.31, -1.13, 2.23, 0.36, 9), (0, 0.68, -1.13, 2.2, 0.36, 9), (0, 0.83, -1.13, 1.91, 0.36, 9))
    p.branch("roller-r0", "undercarriage", "steel", 4, (-1.6, 0.42, -1.45, 0.23), (-1.6, 0.42, -1.49, 0.23))
    p.branch("roller-r1", "undercarriage", "steel", 4, (0, 0.42, -1.45, 0.23), (0, 0.42, -1.49, 0.23))
    p.branch("roller-r2", "undercarriage", "steel", 4, (1.6, 0.42, -1.45, 0.23), (1.6, 0.42, -1.49, 0.23))
    p.cloud("slew", "slew-ring", "track", 4, (0, 0.82, 0, 0.66, 0.66), (0, 1.06, 0, 0.66, 0.66))
    p.cloud("deck", "upper", "gold", 4, (-0.41, 1.06, 0.0075, 1.85, 1.4725, 16), (-0.41, 1.4, 0.0075, 1.85, 1.4725, 16))
    p.cloud("engine", "upper", "gold", 5, (-1.32, 1.36, 0, 0.94, 1.37, 16), (-1.32, 2.3, 0, 0.94, 1.37, 16))
    p.cloud("tail", "counterweight", "rear", 5, (-2.5445, 1.08, 0, 0.2845, 1.37, 16), (-2.5445, 2.25, 0, 0.2845, 1.37, 16))
    p.cloud("cab", "upper", "cab", 5, (0.53, 1.42, 0.895, 0.91, 0.475, 16), (0.53, 2.94, 0.895, 0.91, 0.475, 16))
    p.cloud("roof", "upper", "gold", 6, (0.495, 2.91, 0.895, 0.875, 0.475, 16), (0.495, 3.05, 0.895, 0.875, 0.475, 16))
    p.branch("boom", "boom", "gold", 5, (0.08, 1.8, -0.08, 0.24), (2.3, 3.69, -0.08, 0.35), (5.53, 3.93, -0.08, 0.19))
    p.branch("stick", "stick", "arm", 6, (5.75, 4.7, -0.08, 0.12), (5.52, 3.84, -0.08, 0.22), (6.02, 1, -0.08, 0.15))
    p.branch("boom-cyl", "boom-cyl", "arm", 7, (0.51, 1.2, -0.09, 0.1), (1.56, 2.5, -0.09, 0.1))
    p.branch("boom-rod", "boom-rod", "ram", 7, (1.51, 2.42, -0.09, 0.058), (2.24, 3.4, -0.09, 0.058))
    p.branch("stick-cyl", "stick-cyl", "arm", 7, (2.62, 3.79, -0.09, 0.075), (4.51, 4.39, -0.09, 0.075))
    p.branch("stick-rod", "stick-rod", "ram", 7, (4.42, 4.32, -0.09, 0.044), (5.84, 4.75, -0.09, 0.044))
    p.branch("bucket-cyl", "bucket-cyl", "arm", 7, (6.05, 3.77, -0.09, 0.071), (6.42, 2.31, -0.09, 0.071))
    p.branch("bucket-rod", "bucket-rod", "ram", 7, (6.39, 2.41, -0.09, 0.039), (6.65, 1.45, -0.09, 0.039))
    p.branch("bucket-link", "bucket-link", "arm", 7, (6.63, 1.47, -0.09, 0.056), (6.43, 0.83, -0.09, 0.056))
    p.branch("idler-link", "idler-link", "arm", 7, (6.01, 1.47, -0.09, 0.05), (6.63, 1.47, -0.09, 0.05))
    p.cloud("scoop", "bucket", "steel", 6, (5.7, -0.24, -0.08, 0.43, 0.57, 9), (6.02, 0.04, -0.08, 0.58, 0.6, 8), (6.39, 0.58, -0.08, 0.21, 0.56, 7), (6.38, 1.08, -0.08, 0.13, 0.42, 7))


draw("🏗️machinery/excavator", "undercarriage", PALETTE, [["Tracked excavator with a hinged digging bucket","Raupenbagger mit gelenkigem Tieflöffel"],["Bent boom and near-vertical dipper over the bucket","Geknickter Ausleger und steiler Stiel über dem Löffel"]], [
    (50, scale50, [1.9,0,4.73,1.49,0.045], ["Rams, bucket links and tread shoes","Zylinder, Koppelstangen und Laufketten"], ["Small hydraulic hose clips","Kleine Hydraulikschellen"]),
    (100, scale100, [1.9,0,4.73,1.49,0.045], ["Articulated arm over twin tracks","Gelenkarm über zwei Ketten"], ["Small hydraulic hose clips","Kleine Hydraulikschellen"]),
    (200, scale200, [1.9,0,4.73,1.49,0.045], ["Separate cab and counterweight","Getrennte Kabine und Gegengewicht"], ["Small hydraulic hose clips","Kleine Hydraulikschellen"]),
    (500, scale500, [1.9,0,4.73,1.49,0.045], ["Long digging arm and crawler","Langer Grabarm und Raupenfahrwerk"], ["Small hydraulic hose clips","Kleine Hydraulikschellen"]),
])
