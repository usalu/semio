"""🌿 A sycamore maple carries a broad billowing dome on a plated grey stem"""
from garden import draw

PALETTE = {
    "bark": ("maple-bark", "neutral-tint", .74),
    "flake": ("maple-bark", "yellow-ochre-pale", .73),
    "twig": ("maple-bark-young", "sepia", .78),
    "leaf": ("maple-leaf-shade", "sap-green", .87),
    "cool": ("maple-leaf-shade", "shadow-blue", .68),
    "sun": ("maple-leaf-sun", "sap-green-pale", .83),
    "honey": ("maple-leaf-sun", "yellow-ochre-pale", .76),
}


def scale50(p):
    p.cloud("flared-bole", "stem", "bark", 1, (-0.05, 0, 0.03, 0.82, 0.79), (0.03, 0.72, 0, 0.61, 0.58), (0.056, 3.54, 0.014, 0.47, 0.45), (0.07, 5.1, 0, 0.406, 0.39))
    p.cloud("old-leader", "leader-1", "bark", 1, (0.05, 4.52, 0, 0.44, 0.42), (0.045, 11.02, 0.02, 0.317, 0.307), (-0.03, 17.09, -0.02, 0.228, 0.219), (0, 21.98, 0, 0.134, 0.13))
    p.dab("peeling-bark-1", "stem", "flake", 3, (-0.13, 0.83, 0.5), (0.18, 0.41, 0.077))
    p.dab("peeling-bark-2", "stem", "flake", 3, (0.19, 1.97, 0.41), (0.13, 0.41, 0.077))
    p.dab("peeling-bark-3", "stem", "flake", 3, (-0.05, 3.06, 0.423), (0.127, 0.41, 0.077))
    p.dab("continuous-dome", "fol-core-high", "leaf", 3, (0.1, 15.28, -0.04), (7.54, 8.05, 7.63))
    p.branch("great-limb-1a", "limb-1a", "twig", 2, (0.06, 4.85, 0, 0.362), (3.15, 6.37, 0.682, 0.278), (5.81, 8.22, 1.2555, 0.187), (7, 8.92, 1.55, 0.13))
    p.dab("billow-1a", "fol-limb-1a", "sun", 4, (7, 10.03, 1.55), (3.37, 3.06, 3.51))
    p.dab("sunlit-edge-1a", "fol-limb-1a", "honey", 5, (7.55, 11.5906, 1.82), (1.6176, 1.1322, 1.5795))
    p.branch("great-limb-1b", "limb-1b", "twig", 2, (0.06, 4.85, 0, 0.362), (0.8145, 6.37, 3.0756, 0.278), (1.5023, 8.22, 5.6619, 0.187), (1.81, 9.12, 6.99, 0.13))
    p.dab("billow-1b", "fol-limb-1b", "leaf", 4, (1.81, 10.23, 6.99), (3.81, 2.94, 3.42))
    p.branch("great-limb-1c", "limb-1c", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.9835, 6.37, 1.3288, 0.278), (-5.5029, 8.22, 2.4462, 0.187), (-6.63, 9.41, 3.02, 0.13))
    p.dab("billow-1c", "fol-limb-1c", "honey", 4, (-6.63, 10.52, 3.02), (3.74, 3.14, 3.75))
    p.dab("sunlit-edge-1c", "fol-limb-1c", "honey", 5, (-6.08, 12.1214, 3.29), (1.7952, 1.1618, 1.6875))
    p.branch("great-limb-1d", "limb-1d", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.4345, 6.37, -2.0152, 0.278), (-4.4903, 8.22, -3.7098, 0.187), (-5.41, 9.16, -4.58, 0.13))
    p.dab("billow-1d", "fol-limb-1d", "sun", 4, (-5.41, 10.27, -4.58), (3.62, 3.04, 3.5))
    p.branch("great-limb-1e", "limb-1e", "twig", 2, (0.06, 4.85, 0, 0.362), (1.6605, 6.37, -2.7676, 0.278), (3.0627, 8.22, -5.0949, 0.187), (3.69, 9.42, -6.29, 0.13))
    p.dab("billow-1e", "fol-limb-1e", "cool", 4, (3.69, 10.53, -6.29), (3.82, 3.21, 3.3))
    p.dab("billow-2a", "fol-limb-2a", "leaf", 4, (5.38, 14.55, 4.61), (4.14, 3.56, 3.94))
    p.dab("billow-2b", "fol-limb-2b", "sun", 4, (-4.9, 14.98, 4.65), (4.05, 3.71, 4.07))
    p.dab("billow-2c", "fol-limb-2c", "leaf", 4, (-5.15, 14.86, -4.83), (4.18, 3.52, 3.97))
    p.dab("billow-2d", "fol-limb-2d", "honey", 4, (5.11, 15.32, -4.38), (4.1, 3.66, 4.12))
    p.dab("sunlit-edge-2d", "fol-limb-2d", "honey", 5, (5.66, 17.1866, -4.11), (1.968, 1.3542, 1.854))
    p.dab("billow-3a", "fol-limb-3a", "sun", 4, (5.41, 18.98, 0.34), (3.76, 3.03, 3.66))
    p.dab("billow-3b", "fol-limb-3b", "leaf", 4, (0.13, 19.37, 5.22), (3.68, 3.33, 3.7))
    p.dab("sunlit-edge-3b", "fol-limb-3b", "honey", 5, (0.68, 21.0683, 5.49), (1.7664, 1.2321, 1.665))
    p.dab("billow-3c", "fol-limb-3c", "sun", 4, (-5.38, 19.12, -0.46), (3.61, 3.23, 3.62))
    p.dab("billow-3d", "fol-limb-3d", "cool", 4, (-0.11, 19.51, -5.22), (3.82, 3.16, 3.52))
    p.dab("billow-4a", "fol-limb-4a", "sun", 4, (1.78, 22.26, 3.13), (3.19, 2.41, 2.92))
    p.dab("sunlit-edge-4a", "fol-limb-4a", "honey", 5, (2.33, 23.4891, 3.4), (1.5312, 0.8917, 1.314))
    p.dab("billow-4b", "fol-limb-4b", "honey", 4, (-3.52, 22.49, 0.21), (2.98, 2.46, 3.11))
    p.dab("billow-4c", "fol-limb-4c", "leaf", 4, (1.79, 22.38, -3.18), (2.91, 2.43, 3.03))
    p.dab("summit", "fol-top", "sun", 5, (0.04, 23.05, 0.05), (3.34, 2.06, 3.21))


def scale100(p):
    p.cloud("flared-bole", "stem", "bark", 1, (-0.05, 0, 0.03, 0.86, 0.79), (0.03, 0.72, 0, 0.61, 0.58), (0.056, 3.54, 0.014, 0.47, 0.45), (0.07, 5.1, 0, 0.406, 0.39))
    p.cloud("old-leader", "leader-1", "bark", 1, (0.05, 4.52, 0, 0.44, 0.42), (0.045, 11.02, 0.02, 0.317, 0.307), (-0.03, 17.09, -0.02, 0.228, 0.219), (0, 21.98, 0, 0.134, 0.13))
    p.dab("peeling-bark-1", "stem", "flake", 3, (-0.13, 0.83, 0.5), (0.18, 0.41, 0.077))
    p.dab("peeling-bark-2", "stem", "flake", 3, (0.19, 1.97, 0.41), (0.13, 0.41, 0.077))
    p.dab("peeling-bark-3", "stem", "flake", 3, (-0.05, 3.06, 0.423), (0.127, 0.41, 0.077))
    p.dab("continuous-dome", "fol-core-high", "leaf", 3, (0.1, 15.28, -0.04), (7.54, 8.05, 7.63))
    p.branch("great-limb-1a", "limb-1a", "twig", 2, (0.06, 4.85, 0, 0.362), (3.15, 6.37, 0.682, 0.278), (5.81, 8.22, 1.2555, 0.187), (7, 8.92, 1.55, 0.13))
    p.dab("billow-1a", "fol-limb-1a", "sun", 4, (7, 10.03, 1.55), (3.413, 3.06, 3.51))
    p.dab("sunlit-edge-1a", "fol-limb-1a", "honey", 5, (7.55, 11.5906, 1.82), (1.6176, 1.1322, 1.5795))
    p.branch("great-limb-1b", "limb-1b", "twig", 2, (0.06, 4.85, 0, 0.362), (0.8145, 6.37, 3.0756, 0.278), (1.5023, 8.22, 5.6619, 0.187), (1.81, 9.12, 6.99, 0.13))
    p.dab("billow-1b", "fol-limb-1b", "leaf", 4, (1.81, 10.23, 6.99), (3.853, 2.94, 3.42))
    p.branch("great-limb-1c", "limb-1c", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.9835, 6.37, 1.3288, 0.278), (-5.5029, 8.22, 2.4462, 0.187), (-6.63, 9.41, 3.02, 0.13))
    p.dab("billow-1c", "fol-limb-1c", "honey", 4, (-6.63, 10.52, 3.02), (3.783, 3.14, 3.75))
    p.dab("sunlit-edge-1c", "fol-limb-1c", "honey", 5, (-6.08, 12.1214, 3.29), (1.7952, 1.1618, 1.6875))
    p.branch("great-limb-1d", "limb-1d", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.4345, 6.37, -2.0152, 0.278), (-4.4903, 8.22, -3.7098, 0.187), (-5.41, 9.16, -4.58, 0.13))
    p.dab("billow-1d", "fol-limb-1d", "sun", 4, (-5.41, 10.27, -4.58), (3.663, 3.04, 3.5))
    p.branch("great-limb-1e", "limb-1e", "twig", 2, (0.06, 4.85, 0, 0.362), (1.6605, 6.37, -2.7676, 0.278), (3.0627, 8.22, -5.0949, 0.187), (3.69, 9.42, -6.29, 0.13))
    p.dab("billow-1e", "fol-limb-1e", "cool", 4, (3.69, 10.53, -6.29), (3.863, 3.21, 3.3))
    p.dab("billow-2a", "fol-limb-2a", "leaf", 4, (5.38, 14.55, 4.61), (4.183, 3.56, 3.94))
    p.dab("billow-2b", "fol-limb-2b", "sun", 4, (-4.9, 14.98, 4.65), (4.093, 3.71, 4.07))
    p.dab("billow-2c", "fol-limb-2c", "leaf", 4, (-5.15, 14.86, -4.83), (4.223, 3.52, 3.97))
    p.dab("billow-2d", "fol-limb-2d", "honey", 4, (5.11, 15.32, -4.38), (4.143, 3.66, 4.12))
    p.dab("sunlit-edge-2d", "fol-limb-2d", "honey", 5, (5.66, 17.1866, -4.11), (1.968, 1.3542, 1.854))
    p.dab("billow-3a", "fol-limb-3a", "sun", 4, (5.41, 18.98, 0.34), (3.803, 3.03, 3.66))
    p.dab("billow-3b", "fol-limb-3b", "leaf", 4, (0.13, 19.37, 5.22), (3.723, 3.33, 3.7))
    p.dab("sunlit-edge-3b", "fol-limb-3b", "honey", 5, (0.68, 21.0683, 5.49), (1.7664, 1.2321, 1.665))
    p.dab("billow-3c", "fol-limb-3c", "sun", 4, (-5.38, 19.12, -0.46), (3.653, 3.23, 3.62))
    p.dab("billow-3d", "fol-limb-3d", "cool", 4, (-0.11, 19.51, -5.22), (3.863, 3.16, 3.52))
    p.dab("billow-4a", "fol-limb-4a", "sun", 4, (1.78, 22.26, 3.13), (3.233, 2.41, 2.92))
    p.dab("sunlit-edge-4a", "fol-limb-4a", "honey", 5, (2.33, 23.4891, 3.4), (1.5312, 0.8917, 1.314))
    p.dab("billow-4b", "fol-limb-4b", "honey", 4, (-3.52, 22.49, 0.21), (3.023, 2.46, 3.11))
    p.dab("billow-4c", "fol-limb-4c", "leaf", 4, (1.79, 22.38, -3.18), (2.953, 2.43, 3.03))
    p.dab("summit", "fol-top", "sun", 5, (0.04, 23.05, 0.05), (3.34, 2.06, 3.21))


def scale200(p):
    p.cloud("flared-bole", "stem", "bark", 1, (-0.05, 0, 0.03, 0.92, 0.79), (0.03, 0.72, 0, 0.61, 0.58), (0.056, 3.54, 0.014, 0.47, 0.45), (0.07, 5.1, 0, 0.406, 0.39))
    p.cloud("old-leader", "leader-1", "bark", 1, (0.05, 4.52, 0, 0.44, 0.42), (0.045, 11.02, 0.02, 0.317, 0.307), (-0.03, 17.09, -0.02, 0.228, 0.219), (0, 21.98, 0, 0.134, 0.13))
    p.dab("peeling-bark-2", "stem", "flake", 3, (0.19, 1.97, 0.41), (0.13, 0.41, 0.077))
    p.dab("continuous-dome", "fol-core-high", "leaf", 3, (0.1, 15.28, -0.04), (7.54, 8.05, 7.63))
    p.branch("great-limb-1a", "limb-1a", "twig", 2, (0.06, 4.85, 0, 0.362), (3.15, 6.37, 0.682, 0.278), (5.81, 8.22, 1.2555, 0.187), (7, 8.92, 1.55, 0.13))
    p.dab("billow-1a", "fol-limb-1a", "sun", 4, (7, 10.03, 1.55), (3.46, 3.06, 3.51))
    p.branch("great-limb-1b", "limb-1b", "twig", 2, (0.06, 4.85, 0, 0.362), (0.8145, 6.37, 3.0756, 0.278), (1.5023, 8.22, 5.6619, 0.187), (1.81, 9.12, 6.99, 0.13))
    p.dab("billow-1b", "fol-limb-1b", "leaf", 4, (1.81, 10.23, 6.99), (3.9, 2.94, 3.42))
    p.branch("great-limb-1c", "limb-1c", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.9835, 6.37, 1.3288, 0.278), (-5.5029, 8.22, 2.4462, 0.187), (-6.63, 9.41, 3.02, 0.13))
    p.dab("billow-1c", "fol-limb-1c", "honey", 4, (-6.63, 10.52, 3.02), (3.83, 3.14, 3.75))
    p.branch("great-limb-1d", "limb-1d", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.4345, 6.37, -2.0152, 0.278), (-4.4903, 8.22, -3.7098, 0.187), (-5.41, 9.16, -4.58, 0.13))
    p.dab("billow-1d", "fol-limb-1d", "sun", 4, (-5.41, 10.27, -4.58), (3.71, 3.04, 3.5))
    p.branch("great-limb-1e", "limb-1e", "twig", 2, (0.06, 4.85, 0, 0.362), (1.6605, 6.37, -2.7676, 0.278), (3.0627, 8.22, -5.0949, 0.187), (3.69, 9.42, -6.29, 0.13))
    p.dab("billow-1e", "fol-limb-1e", "cool", 4, (3.69, 10.53, -6.29), (3.91, 3.21, 3.3))
    p.dab("billow-2a", "fol-limb-2a", "leaf", 4, (5.38, 14.55, 4.61), (4.23, 3.56, 3.94))
    p.dab("billow-2b", "fol-limb-2b", "sun", 4, (-4.9, 14.98, 4.65), (4.14, 3.71, 4.07))
    p.dab("billow-2c", "fol-limb-2c", "leaf", 4, (-5.15, 14.86, -4.83), (4.27, 3.52, 3.97))
    p.dab("billow-2d", "fol-limb-2d", "honey", 4, (5.11, 15.32, -4.38), (4.19, 3.66, 4.12))
    p.dab("billow-3a", "fol-limb-3a", "sun", 4, (5.41, 18.98, 0.34), (3.85, 3.03, 3.66))
    p.dab("billow-3b", "fol-limb-3b", "leaf", 4, (0.13, 19.37, 5.22), (3.77, 3.33, 3.7))
    p.dab("billow-3c", "fol-limb-3c", "sun", 4, (-5.38, 19.12, -0.46), (3.7, 3.23, 3.62))
    p.dab("billow-3d", "fol-limb-3d", "cool", 4, (-0.11, 19.51, -5.22), (3.91, 3.16, 3.52))
    p.dab("billow-4a", "fol-limb-4a", "sun", 4, (1.78, 22.26, 3.13), (3.28, 2.41, 2.92))
    p.dab("billow-4b", "fol-limb-4b", "honey", 4, (-3.52, 22.49, 0.21), (3.07, 2.46, 3.11))
    p.dab("billow-4c", "fol-limb-4c", "leaf", 4, (1.79, 22.38, -3.18), (3, 2.43, 3.03))
    p.dab("summit", "fol-top", "sun", 5, (0.04, 23.05, 0.05), (3.34, 2.06, 3.21))


def scale500(p):
    p.cloud("flared-bole", "stem", "bark", 1, (-0.05, 0, 0.03, 0.99, 0.79), (0.03, 0.72, 0, 0.61, 0.58), (0.056, 3.54, 0.014, 0.47, 0.45), (0.07, 5.1, 0, 0.406, 0.39))
    p.cloud("old-leader", "leader-1", "bark", 1, (0.05, 4.52, 0, 0.44, 0.42), (0.045, 11.02, 0.02, 0.317, 0.307), (-0.03, 17.09, -0.02, 0.228, 0.219), (0, 21.98, 0, 0.134, 0.13))
    p.dab("peeling-bark-2", "stem", "flake", 3, (0.19, 1.97, 0.41), (0.13, 0.41, 0.077))
    p.dab("continuous-dome", "fol-core-high", "leaf", 3, (0.1, 15.28, -0.04), (7.54, 8.05, 7.63))
    p.branch("great-limb-1a", "limb-1a", "twig", 2, (0.06, 4.85, 0, 0.362), (3.15, 6.37, 0.682, 0.278), (5.81, 8.22, 1.2555, 0.187), (7, 8.92, 1.55, 0.13))
    p.dab("billow-1a", "fol-limb-1a", "sun", 4, (7, 10.03, 1.55), (3.53, 3.06, 3.51))
    p.branch("great-limb-1b", "limb-1b", "twig", 2, (0.06, 4.85, 0, 0.362), (0.8145, 6.37, 3.0756, 0.278), (1.5023, 8.22, 5.6619, 0.187), (1.81, 9.12, 6.99, 0.13))
    p.dab("billow-1b", "fol-limb-1b", "leaf", 4, (1.81, 10.23, 6.99), (3.97, 2.94, 3.42))
    p.branch("great-limb-1c", "limb-1c", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.9835, 6.37, 1.3288, 0.278), (-5.5029, 8.22, 2.4462, 0.187), (-6.63, 9.41, 3.02, 0.13))
    p.dab("billow-1c", "fol-limb-1c", "honey", 4, (-6.63, 10.52, 3.02), (3.9, 3.14, 3.75))
    p.branch("great-limb-1d", "limb-1d", "twig", 2, (0.06, 4.85, 0, 0.362), (-2.4345, 6.37, -2.0152, 0.278), (-4.4903, 8.22, -3.7098, 0.187), (-5.41, 9.16, -4.58, 0.13))
    p.dab("billow-1d", "fol-limb-1d", "sun", 4, (-5.41, 10.27, -4.58), (3.78, 3.04, 3.5))
    p.branch("great-limb-1e", "limb-1e", "twig", 2, (0.06, 4.85, 0, 0.362), (1.6605, 6.37, -2.7676, 0.278), (3.0627, 8.22, -5.0949, 0.187), (3.69, 9.42, -6.29, 0.13))
    p.dab("billow-1e", "fol-limb-1e", "cool", 4, (3.69, 10.53, -6.29), (3.98, 3.21, 3.3))
    p.dab("billow-2a", "fol-limb-2a", "leaf", 4, (5.38, 14.55, 4.61), (4.3, 3.56, 3.94))
    p.dab("billow-2b", "fol-limb-2b", "sun", 4, (-4.9, 14.98, 4.65), (4.21, 3.71, 4.07))
    p.dab("billow-2c", "fol-limb-2c", "leaf", 4, (-5.15, 14.86, -4.83), (4.34, 3.52, 3.97))
    p.dab("billow-2d", "fol-limb-2d", "honey", 4, (5.11, 15.32, -4.38), (4.26, 3.66, 4.12))
    p.dab("billow-3a", "fol-limb-3a", "sun", 4, (5.41, 18.98, 0.34), (3.92, 3.03, 3.66))
    p.dab("billow-3b", "fol-limb-3b", "leaf", 4, (0.13, 19.37, 5.22), (3.84, 3.33, 3.7))
    p.dab("billow-3c", "fol-limb-3c", "sun", 4, (-5.38, 19.12, -0.46), (3.77, 3.23, 3.62))
    p.dab("billow-3d", "fol-limb-3d", "cool", 4, (-0.11, 19.51, -5.22), (3.98, 3.16, 3.52))
    p.dab("billow-4a", "fol-limb-4a", "sun", 4, (1.78, 22.26, 3.13), (3.35, 2.41, 2.92))
    p.dab("billow-4b", "fol-limb-4b", "honey", 4, (-3.52, 22.49, 0.21), (3.14, 2.46, 3.11))
    p.dab("billow-4c", "fol-limb-4c", "leaf", 4, (1.79, 22.38, -3.18), (3.07, 2.43, 3.03))
    p.dab("summit", "fol-top", "sun", 5, (0.04, 23.05, 0.05), (3.34, 2.06, 3.21))


draw("sycamore-maple", "root-plate", PALETTE, [["A sycamore maple carries a broad billowing dome on a plated grey stem","Ein Bergahorn trägt eine breite wallende Kuppel auf einem grauen Plattenstamm"],["Five large lower scaffolds frame the base of the crown","Fünf kräftige untere Leitäste rahmen den Kronenansatz"]], [
    (50, scale50, [0,0,7.36,7.03,0.047], ["Pale bark islands cross the broad old stem","Helle Rindeninseln überziehen den breiten alten Stamm"], ["Fine leaf teeth and samaras dissolve in the layered washes","Feine Blattzähne und Flügelfrüchte gehen in den geschichteten Lasuren auf"]),
    (100, scale100, [0,0,7.36,7.03,0.047], ["Lower leaf clouds overlap the ascending forks","Untere Laubwolken überlappen die aufsteigenden Gabeln"], ["Fine leaf teeth and samaras dissolve in the layered washes","Feine Blattzähne und Flügelfrüchte gehen in den geschichteten Lasuren auf"]),
    (200, scale200, [0,0,7.36,7.03,0.047], ["Wide billows climb to the domed crown","Breite Laubwogen steigen zur Kuppelkrone auf"], ["Fine leaf teeth and samaras dissolve in the layered washes","Feine Blattzähne und Flügelfrüchte gehen in den geschichteten Lasuren auf"]),
    (500, scale500, [0,0,7.36,7.03,0.047], ["The plated grey trunk anchors the broad crown","Der graue Plattenstamm trägt die breite Krone"], ["Fine leaf teeth and samaras dissolve in the layered washes","Feine Blattzähne und Flügelfrüchte gehen in den geschichteten Lasuren auf"]),
])
