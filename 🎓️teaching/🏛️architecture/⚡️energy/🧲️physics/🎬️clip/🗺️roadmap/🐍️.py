"""🗺️ Physical-fundamentals roadmap — the Fahrplan that opens the video, ahead of power and energy.

Six cards light up in order: power and energy, conservation, the heat pump, radiation, thermal mass, sensible and latent heat.
"""

import importlib
import sys
from pathlib import Path

_WORKSPACE_ROOT = next(p for p in Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if str(_WORKSPACE_ROOT) not in sys.path:
    sys.path.insert(0, str(_WORKSPACE_ROOT))

from manim import *

_roadmap = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🗺️roadmap.🐍️")
RoadmapScene = _roadmap.RoadmapScene
_visuals = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎨️visuals.🐍️")
load_vo_timing = _visuals.load_vo_timing

_VO_TIMING = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🎬️clip.📁️output.🐍️").speech_root(Path(__file__).resolve().parent) / "timing.json"
if _VO_TIMING.is_file():
    load_vo_timing(_VO_TIMING)


#region Beat1 – Roadmap of the video
class Beat1_Fahrplan(RoadmapScene):
    """🗺️ Roadmap of the physical fundamentals as six cards that light up in order."""

    NARRATION = [
        ("intro",
         "In this video we clarify six physical fundamentals, one after the other.",
         "In diesem Video klären wir sechs physikalische Grundlagen, eine nach der anderen."),
        ("leistung",
         "We start with power and energy: how fast does energy flow, and what does a kilowatt-hour count?",
         "Am Anfang stehen Leistung und Energie: Wie schnell fließt Energie, und was zählt eine Kilowattstunde?"),
        ("erhaltung",
         "After that we see that no energy is lost. It only changes its form.",
         "Danach sehen wir, dass keine Energie verloren geht. Sie wechselt nur ihre Form."),
        ("waermepumpe",
         "A heat pump can also lift energy to a higher temperature level.",
         "Eine Wärmepumpe kann Energie außerdem auf ein höheres Temperaturniveau heben."),
        ("strahlung",
         "From the sun, energy arrives as radiation: short-wave it gets in, long-wave it stays trapped.",
         "Von der Sonne kommt Energie als Strahlung: Kurzwellig gelangt sie herein, langwellig bleibt sie gefangen."),
        ("masse",
         "Indoors, thermal mass stores this heat and releases it again later.",
         "Drinnen speichert die thermische Masse diese Wärme und gibt sie zeitversetzt wieder ab."),
        ("latent",
         "Finally we distinguish between sensible and latent heat.",
         "Am Ende unterscheiden wir noch zwischen sensibler und latenter Wärme."),
    ]
    TOPIC_ENDS = ("latent",)

    CARD_HEIGHT = 3.9
    ROW_Y = 0.35
    PICTOGRAM_HEIGHT = 1.9
    HEADING = ("The roadmap of this video", "Der Fahrplan des Videos")
    STEPS = [
        {"key": "leistung", "name": ("Power, energy", "Leistung, Energie"), "symbols": r"P,\;E", "pictogram": "bars"},
        {"key": "erhaltung", "name": ("Conservation", "Erhaltung"), "symbols": (r"E_{\mathrm{in}},\;E_{\mathrm{out}}", r"E_{\mathrm{ein}},\;E_{\mathrm{aus}}"), "pictogram": "balance"},
        {"key": "waermepumpe", "name": ("Heat pump", "Wärmepumpe"), "symbols": r"\mathrm{COP}", "pictogram": "heat-pump"},
        {"key": "strahlung", "name": ("Radiation", "Strahlung"), "symbols": r"g,\;I_{\mathrm{s}}", "pictogram": "sun"},
        {"key": "masse", "name": ("Thermal mass", "Therm. Masse"), "symbols": r"c,\;m,\;\Delta\theta", "pictogram": "wall"},
        {"key": "latent", "name": ("Sensible, latent", "Sensibel, latent"), "symbols": r"Q_{\mathrm{sens}},\;Q_{\mathrm{lat}}", "pictogram": "droplets"},
    ]
#endregion
