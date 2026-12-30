# Sabine and Eyring room decay estimates

For each octave band the surface-area-weighted absorption is A/S. The Eyring estimate uses the effective absorbing area −S × ln(1 − A/S). The propagation-speed and room-volume factor is the same one already used by the Sabine estimate. Both results are reported in seconds. [Arup Strutt reverberation time documentation](https://strutt.arup.com/help/Building_Acoustics/RTInsert.htm)

When absorption is zero there is no finite diffuse-decay estimate. Eyring approaches zero as the whole room approaches perfect absorption. The two estimates approach each other at low absorption. [Acoustic Simulation and Visualization Algorithms, Rheinland-Pfälzische Technische Universität](https://kluedo.ub.rptu.de/frontdoor/deliver/index/docId/1952/file/dissertation_eduard_deines.pdf#page=42)

Studio displays both room estimates by octave alongside the simulated pair decay metrics. The headphone response and the pair metrics use the existing Sabine diffuse tail. Both analytical estimates use surface absorption and the current temperature.
