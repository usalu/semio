"""🎨 A blue upholstered swivel chair rests on five castors"""
from garden import draw

PALETTE = {
    "frame": ("steel-painted", "neutral-tint", .78),
    "plastic": ("pa-plastic", "sepia", .79),
    "rubber": ("rubber", "neutral-tint", .9),
    "cloth": ("fabric-upholstery", "shadow-blue", .78),
    "light": ("fabric-upholstery", "shadow-blue", .73),
}


def scale50(p):
    p.cloud("hub", "base", "plastic", 2, (0, 0.065, 0, 0.054, 0.054), (0, 0.124, 0, 0.066, 0.066), (0, 0.151, 0, 0.047, 0.047))
    p.branch("spoke-front", "arm-front", "frame", 2, (0, 0.115, 0, 0.028), (0.159, 0.102, 0, 0.025), (0.3, 0.073, 0, 0.018))
    p.cloud("fork-front", "swivel-front", "plastic", 3, (0.286, 0.026, 0, 0.018, 0.019), (0.3, 0.077, 0, 0.023, 0.024))
    p.dab("wheel-front-0", "castor-front", "rubber", 2, (0.282, 0.027, -0.022), (0.028, 0.027, 0.013))
    p.dab("wheel-front-2", "castor-front", "rubber", 2, (0.282, 0.027, 0.022), (0.028, 0.027, 0.013))
    p.branch("spoke-side-a", "arm-side-a", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, 0.15105, 0.025), (0.093, 0.073, 0.285, 0.018))
    p.cloud("fork-side-a", "swivel-side-a", "plastic", 3, (0.079, 0.026, 0.285, 0.018, 0.019), (0.093, 0.077, 0.285, 0.023, 0.024))
    p.dab("wheel-side-a-0", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.263), (0.028, 0.027, 0.013))
    p.dab("wheel-side-a-2", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.307), (0.028, 0.027, 0.013))
    p.branch("spoke-side-b", "arm-side-b", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, -0.15105, 0.025), (0.093, 0.073, -0.285, 0.018))
    p.cloud("fork-side-b", "swivel-side-b", "plastic", 3, (0.079, 0.026, -0.285, 0.018, 0.019), (0.093, 0.077, -0.285, 0.023, 0.024))
    p.dab("wheel-side-b-0", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.307), (0.028, 0.027, 0.013))
    p.dab("wheel-side-b-2", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.263), (0.028, 0.027, 0.013))
    p.branch("spoke-back-a", "arm-back-a", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, 0.09328, 0.025), (-0.243, 0.073, 0.176, 0.018))
    p.cloud("fork-back-a", "swivel-back-a", "plastic", 3, (-0.257, 0.026, 0.176, 0.018, 0.019), (-0.243, 0.077, 0.176, 0.023, 0.024))
    p.dab("wheel-back-a-0", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.154), (0.028, 0.027, 0.013))
    p.dab("wheel-back-a-2", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.198), (0.028, 0.027, 0.013))
    p.branch("spoke-back-b", "arm-back-b", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, -0.09328, 0.025), (-0.243, 0.073, -0.176, 0.018))
    p.cloud("fork-back-b", "swivel-back-b", "plastic", 3, (-0.257, 0.026, -0.176, 0.018, 0.019), (-0.243, 0.077, -0.176, 0.023, 0.024))
    p.dab("wheel-back-b-0", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.198), (0.028, 0.027, 0.013))
    p.dab("wheel-back-b-2", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.154), (0.028, 0.027, 0.013))
    p.cloud("column-sleeve", "column-sleeve", "plastic", 3, (0, 0.113, 0, 0.041, 0.041), (0, 0.243, 0, 0.038, 0.038))
    p.cloud("column", "column", "frame", 3, (0, 0.18, 0, 0.03, 0.03), (0, 0.349, 0, 0.031, 0.031))
    p.cloud("seat-pan", "seat", "plastic", 4, (0.025, 0.323, 0, 0.187, 0.184, 9), (0.014, 0.361, 0, 0.225, 0.217, 9))
    p.cloud("seat-cushion", "seat", "cloth", 5, (0.012, 0.351, 0, 0.218, 0.212, 9), (0.014, 0.379, 0, 0.237, 0.231, 8), (0.011, 0.415, 0, 0.236, 0.227, 7), (0.003, 0.426, 0, 0.212, 0.21, 7))
    p.cloud("back-spine", "backrest", "frame", 3, (-0.186, 0.356, 0, 0.028, 0.055), (-0.231, 0.54, 0, 0.026, 0.057), (-0.27, 0.777, 0, 0.026, 0.053))
    p.cloud("swept-back", "backrest", "cloth", 5, (-0.241, 0.501, 0, 0.033, 0.141, 5), (-0.264, 0.627, 0, 0.049, 0.203, 7), (-0.281, 0.828, 0, 0.044, 0.213, 7), (-0.301, 0.982, 0, 0.043, 0.202, 7), (-0.3, 1.003, 0, 0.034, 0.18, 6))
    p.cloud("lumbar-highlight", "backrest", "light", 6, (-0.22, 0.55, 0, 0.017, 0.127, 5), (-0.215, 0.627, 0, 0.028, 0.173, 6), (-0.239, 0.693, 0, 0.015, 0.154, 6))


def scale100(p):
    p.cloud("hub", "base", "plastic", 2, (0, 0.065, 0, 0.054, 0.054), (0, 0.124, 0, 0.066, 0.066), (0, 0.151, 0, 0.047, 0.047))
    p.branch("spoke-front", "arm-front", "frame", 2, (0, 0.115, 0, 0.028), (0.159, 0.102, 0, 0.025), (0.3, 0.073, 0, 0.018))
    p.cloud("fork-front", "swivel-front", "plastic", 3, (0.286, 0.026, 0, 0.018, 0.019), (0.3, 0.077, 0, 0.023, 0.024))
    p.dab("wheel-front-0", "castor-front", "rubber", 2, (0.282, 0.027, -0.022), (0.028, 0.027, 0.014))
    p.dab("wheel-front-2", "castor-front", "rubber", 2, (0.282, 0.027, 0.022), (0.028, 0.027, 0.014))
    p.branch("spoke-side-a", "arm-side-a", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, 0.15105, 0.025), (0.093, 0.073, 0.285, 0.018))
    p.cloud("fork-side-a", "swivel-side-a", "plastic", 3, (0.079, 0.026, 0.285, 0.018, 0.019), (0.093, 0.077, 0.285, 0.023, 0.024))
    p.dab("wheel-side-a-0", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.263), (0.028, 0.027, 0.014))
    p.dab("wheel-side-a-2", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.307), (0.028, 0.027, 0.014))
    p.branch("spoke-side-b", "arm-side-b", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, -0.15105, 0.025), (0.093, 0.073, -0.285, 0.018))
    p.cloud("fork-side-b", "swivel-side-b", "plastic", 3, (0.079, 0.026, -0.285, 0.018, 0.019), (0.093, 0.077, -0.285, 0.023, 0.024))
    p.dab("wheel-side-b-0", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.307), (0.028, 0.027, 0.014))
    p.dab("wheel-side-b-2", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.263), (0.028, 0.027, 0.014))
    p.branch("spoke-back-a", "arm-back-a", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, 0.09328, 0.025), (-0.243, 0.073, 0.176, 0.018))
    p.cloud("fork-back-a", "swivel-back-a", "plastic", 3, (-0.257, 0.026, 0.176, 0.018, 0.019), (-0.243, 0.077, 0.176, 0.023, 0.024))
    p.dab("wheel-back-a-0", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.154), (0.028, 0.027, 0.014))
    p.dab("wheel-back-a-2", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.198), (0.028, 0.027, 0.014))
    p.branch("spoke-back-b", "arm-back-b", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, -0.09328, 0.025), (-0.243, 0.073, -0.176, 0.018))
    p.cloud("fork-back-b", "swivel-back-b", "plastic", 3, (-0.257, 0.026, -0.176, 0.018, 0.019), (-0.243, 0.077, -0.176, 0.023, 0.024))
    p.dab("wheel-back-b-0", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.198), (0.028, 0.027, 0.014))
    p.dab("wheel-back-b-2", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.154), (0.028, 0.027, 0.014))
    p.cloud("column-sleeve", "column-sleeve", "plastic", 3, (0, 0.113, 0, 0.041, 0.041), (0, 0.243, 0, 0.038, 0.038))
    p.cloud("column", "column", "frame", 3, (0, 0.18, 0, 0.03, 0.03), (0, 0.349, 0, 0.031, 0.031))
    p.cloud("seat-pan", "seat", "plastic", 4, (0.025, 0.323, 0, 0.187, 0.184, 9), (0.014, 0.361, 0, 0.225, 0.217, 9))
    p.cloud("seat-cushion", "seat", "cloth", 5, (0.012, 0.351, 0, 0.218, 0.212, 9), (0.014, 0.379, 0, 0.237, 0.231, 8), (0.011, 0.415, 0, 0.236, 0.227, 7), (0.003, 0.426, 0, 0.212, 0.21, 7))
    p.cloud("back-spine", "backrest", "frame", 3, (-0.186, 0.356, 0, 0.028, 0.055), (-0.231, 0.54, 0, 0.026, 0.057), (-0.27, 0.777, 0, 0.026, 0.053))
    p.cloud("swept-back", "backrest", "cloth", 5, (-0.241, 0.501, 0, 0.033, 0.141, 5), (-0.264, 0.627, 0, 0.049, 0.203, 7), (-0.281, 0.828, 0, 0.044, 0.213, 7), (-0.301, 0.982, 0, 0.043, 0.202, 7), (-0.3, 1.003, 0, 0.034, 0.18, 6))
    p.cloud("lumbar-highlight", "backrest", "light", 6, (-0.22, 0.55, 0, 0.017, 0.127, 5), (-0.215, 0.627, 0, 0.028, 0.173, 6), (-0.239, 0.693, 0, 0.015, 0.154, 6))


def scale200(p):
    p.cloud("hub", "base", "plastic", 2, (0, 0.065, 0, 0.054, 0.054), (0, 0.124, 0, 0.066, 0.066), (0, 0.151, 0, 0.047, 0.047))
    p.branch("spoke-front", "arm-front", "frame", 2, (0, 0.115, 0, 0.028), (0.159, 0.102, 0, 0.025), (0.3, 0.073, 0, 0.018))
    p.cloud("fork-front", "swivel-front", "plastic", 3, (0.286, 0.026, 0, 0.018, 0.019), (0.3, 0.077, 0, 0.023, 0.024))
    p.dab("wheel-front-0", "castor-front", "rubber", 2, (0.282, 0.027, -0.022), (0.028, 0.027, 0.016))
    p.dab("wheel-front-2", "castor-front", "rubber", 2, (0.282, 0.027, 0.022), (0.028, 0.027, 0.016))
    p.branch("spoke-side-a", "arm-side-a", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, 0.15105, 0.025), (0.093, 0.073, 0.285, 0.018))
    p.cloud("fork-side-a", "swivel-side-a", "plastic", 3, (0.079, 0.026, 0.285, 0.018, 0.019), (0.093, 0.077, 0.285, 0.023, 0.024))
    p.dab("wheel-side-a-0", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.263), (0.028, 0.027, 0.016))
    p.dab("wheel-side-a-2", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.307), (0.028, 0.027, 0.016))
    p.branch("spoke-side-b", "arm-side-b", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, -0.15105, 0.025), (0.093, 0.073, -0.285, 0.018))
    p.cloud("fork-side-b", "swivel-side-b", "plastic", 3, (0.079, 0.026, -0.285, 0.018, 0.019), (0.093, 0.077, -0.285, 0.023, 0.024))
    p.dab("wheel-side-b-0", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.307), (0.028, 0.027, 0.016))
    p.dab("wheel-side-b-2", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.263), (0.028, 0.027, 0.016))
    p.branch("spoke-back-a", "arm-back-a", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, 0.09328, 0.025), (-0.243, 0.073, 0.176, 0.018))
    p.cloud("fork-back-a", "swivel-back-a", "plastic", 3, (-0.257, 0.026, 0.176, 0.018, 0.019), (-0.243, 0.077, 0.176, 0.023, 0.024))
    p.dab("wheel-back-a-0", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.154), (0.028, 0.027, 0.016))
    p.dab("wheel-back-a-2", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.198), (0.028, 0.027, 0.016))
    p.branch("spoke-back-b", "arm-back-b", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, -0.09328, 0.025), (-0.243, 0.073, -0.176, 0.018))
    p.cloud("fork-back-b", "swivel-back-b", "plastic", 3, (-0.257, 0.026, -0.176, 0.018, 0.019), (-0.243, 0.077, -0.176, 0.023, 0.024))
    p.dab("wheel-back-b-0", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.198), (0.028, 0.027, 0.016))
    p.dab("wheel-back-b-2", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.154), (0.028, 0.027, 0.016))
    p.cloud("column-sleeve", "column-sleeve", "plastic", 3, (0, 0.113, 0, 0.041, 0.041), (0, 0.243, 0, 0.038, 0.038))
    p.cloud("column", "column", "frame", 3, (0, 0.18, 0, 0.03, 0.03), (0, 0.349, 0, 0.031, 0.031))
    p.cloud("seat-pan", "seat", "plastic", 4, (0.025, 0.323, 0, 0.187, 0.184, 9), (0.014, 0.361, 0, 0.225, 0.217, 9))
    p.cloud("seat-cushion", "seat", "cloth", 5, (0.012, 0.351, 0, 0.218, 0.212, 9), (0.014, 0.379, 0, 0.237, 0.231, 8), (0.011, 0.415, 0, 0.236, 0.227, 7), (0.003, 0.426, 0, 0.212, 0.21, 7))
    p.cloud("back-spine", "backrest", "frame", 3, (-0.186, 0.356, 0, 0.028, 0.055), (-0.231, 0.54, 0, 0.026, 0.057), (-0.27, 0.777, 0, 0.026, 0.053))
    p.cloud("swept-back", "backrest", "cloth", 5, (-0.241, 0.501, 0, 0.033, 0.141, 5), (-0.264, 0.627, 0, 0.049, 0.203, 7), (-0.281, 0.828, 0, 0.044, 0.213, 7), (-0.301, 0.982, 0, 0.043, 0.202, 7), (-0.3, 1.003, 0, 0.034, 0.18, 6))
    p.cloud("lumbar-highlight", "backrest", "light", 6, (-0.22, 0.55, 0, 0.017, 0.127, 5), (-0.215, 0.627, 0, 0.028, 0.173, 6), (-0.239, 0.693, 0, 0.015, 0.154, 6))


def scale500(p):
    p.cloud("hub", "base", "plastic", 2, (0, 0.065, 0, 0.054, 0.054), (0, 0.124, 0, 0.066, 0.066), (0, 0.151, 0, 0.047, 0.047))
    p.branch("spoke-front", "arm-front", "frame", 2, (0, 0.115, 0, 0.028), (0.159, 0.102, 0, 0.025), (0.3, 0.073, 0, 0.018))
    p.cloud("fork-front", "swivel-front", "plastic", 3, (0.286, 0.026, 0, 0.018, 0.019), (0.3, 0.077, 0, 0.023, 0.024))
    p.dab("wheel-front-0", "castor-front", "rubber", 2, (0.282, 0.027, -0.022), (0.028, 0.027, 0.018))
    p.dab("wheel-front-2", "castor-front", "rubber", 2, (0.282, 0.027, 0.022), (0.028, 0.027, 0.018))
    p.branch("spoke-side-a", "arm-side-a", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, 0.15105, 0.025), (0.093, 0.073, 0.285, 0.018))
    p.cloud("fork-side-a", "swivel-side-a", "plastic", 3, (0.079, 0.026, 0.285, 0.018, 0.019), (0.093, 0.077, 0.285, 0.023, 0.024))
    p.dab("wheel-side-a-0", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.263), (0.028, 0.027, 0.018))
    p.dab("wheel-side-a-2", "castor-side-a", "rubber", 2, (0.075, 0.027, 0.307), (0.028, 0.027, 0.018))
    p.branch("spoke-side-b", "arm-side-b", "frame", 2, (0, 0.115, 0, 0.028), (0.04929, 0.102, -0.15105, 0.025), (0.093, 0.073, -0.285, 0.018))
    p.cloud("fork-side-b", "swivel-side-b", "plastic", 3, (0.079, 0.026, -0.285, 0.018, 0.019), (0.093, 0.077, -0.285, 0.023, 0.024))
    p.dab("wheel-side-b-0", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.307), (0.028, 0.027, 0.018))
    p.dab("wheel-side-b-2", "castor-side-b", "rubber", 2, (0.075, 0.027, -0.263), (0.028, 0.027, 0.018))
    p.branch("spoke-back-a", "arm-back-a", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, 0.09328, 0.025), (-0.243, 0.073, 0.176, 0.018))
    p.cloud("fork-back-a", "swivel-back-a", "plastic", 3, (-0.257, 0.026, 0.176, 0.018, 0.019), (-0.243, 0.077, 0.176, 0.023, 0.024))
    p.dab("wheel-back-a-0", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.154), (0.028, 0.027, 0.018))
    p.dab("wheel-back-a-2", "castor-back-a", "rubber", 2, (-0.261, 0.027, 0.198), (0.028, 0.027, 0.018))
    p.branch("spoke-back-b", "arm-back-b", "frame", 2, (0, 0.115, 0, 0.028), (-0.12879, 0.102, -0.09328, 0.025), (-0.243, 0.073, -0.176, 0.018))
    p.cloud("fork-back-b", "swivel-back-b", "plastic", 3, (-0.257, 0.026, -0.176, 0.018, 0.019), (-0.243, 0.077, -0.176, 0.023, 0.024))
    p.dab("wheel-back-b-0", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.198), (0.028, 0.027, 0.018))
    p.dab("wheel-back-b-2", "castor-back-b", "rubber", 2, (-0.261, 0.027, -0.154), (0.028, 0.027, 0.018))
    p.cloud("column-sleeve", "column-sleeve", "plastic", 3, (0, 0.113, 0, 0.041, 0.041), (0, 0.243, 0, 0.038, 0.038))
    p.cloud("column", "column", "frame", 3, (0, 0.18, 0, 0.03, 0.03), (0, 0.349, 0, 0.031, 0.031))
    p.cloud("seat-pan", "seat", "plastic", 4, (0.025, 0.323, 0, 0.187, 0.184, 9), (0.014, 0.361, 0, 0.225, 0.217, 9))
    p.cloud("seat-cushion", "seat", "cloth", 5, (0.012, 0.351, 0, 0.218, 0.212, 9), (0.014, 0.379, 0, 0.237, 0.231, 8), (0.011, 0.415, 0, 0.236, 0.227, 7), (0.003, 0.426, 0, 0.212, 0.21, 7))
    p.cloud("back-spine", "backrest", "frame", 3, (-0.186, 0.356, 0, 0.028, 0.055), (-0.231, 0.54, 0, 0.026, 0.057), (-0.27, 0.777, 0, 0.026, 0.053))
    p.cloud("swept-back", "backrest", "cloth", 5, (-0.241, 0.501, 0, 0.033, 0.141, 5), (-0.264, 0.627, 0, 0.049, 0.203, 7), (-0.281, 0.828, 0, 0.044, 0.213, 7), (-0.301, 0.982, 0, 0.043, 0.202, 7), (-0.3, 1.003, 0, 0.034, 0.18, 6))


draw("🛋️furniture/office-swivel-chair", "base", PALETTE, [["A blue upholstered swivel chair rests on five castors","Ein blau gepolsterter Drehstuhl steht auf fünf Rollen"],["The low seat rises on a central gas spring beneath a tall back","Der tiefe Sitz hebt sich auf einer Gasfeder unter einer hohen Lehne"]], [
    (50, scale50, [0,0,0.276,0.265,0.004], ["The seat cushion and lumbar pad carry separate blue washes","Sitzkissen und Lendenpolster tragen getrennte blaue Lasuren"], ["Stitching and wheel bearings merge into the washes","Nähte und Radlager gehen in den Lasuren auf"]),
    (100, scale100, [0,0,0.276,0.265,0.004], ["Five split castors sit beneath the star base","Fünf Doppelrollen sitzen unter dem Sternfuß"], ["Stitching and wheel bearings merge into the washes","Nähte und Radlager gehen in den Lasuren auf"]),
    (200, scale200, [0,0,0.276,0.265,0.004], ["Seat and back retain their rounded edges","Sitz und Lehne behalten ihre gerundeten Kanten"], ["Stitching and wheel bearings merge into the washes","Nähte und Radlager gehen in den Lasuren auf"]),
    (500, scale500, [0,0,0.276,0.265,0.004], ["The five-spoke base remains under the blue cushion","Der fünfstrahlige Fuß bleibt unter dem blauen Polster"], ["Stitching and wheel bearings merge into the washes","Nähte und Radlager gehen in den Lasuren auf"]),
])
