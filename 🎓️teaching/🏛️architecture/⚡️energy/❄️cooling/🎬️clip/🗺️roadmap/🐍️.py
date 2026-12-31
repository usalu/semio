"""🗺️ Cooling roadmap — the Fahrplan that opens the Kühlung video, ahead of heating versus cooling.

Six cards light up in the order of the chapters; ventilation hands the load over at card three, the last card hands the cooling demand to the energy balance.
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
    """🗺️ Roadmap of the cooling video as six cards in chapter order, with the ventilation load coming in and the cooling demand going out."""

    NARRATION = [
        ("intro",
         "Now we turn to summer and to cooling. The video follows six steps.",
         "Jetzt geht es um den Sommer und um die Kühlung. Das Video folgt dabei sechs Schritten."),
        ("vergleich",
         "First we compare heating and cooling, because in summer the heat gains become the problem.",
         "Zuerst vergleichen wir Heizen und Kühlen, denn im Sommer werden die Wärmegewinne zum Problem."),
        ("intern",
         r"Some of them arise in the room itself: the internal loads $\dot{Q}_{\mathrm{i}}$ from people, devices and lighting.",
         r"Ein Teil davon entsteht im Raum selbst: die internen Lasten $\dot{Q}_{\mathrm{i}}$ von Personen, Geräten und Beleuchtung."),
        ("transmission",
         r"From outside come transmission $\dot{Q}_{\mathrm{T}}$ with the thermal mass and the ventilation load $\dot{Q}_{\mathrm{V}}$ handed over by the ventilation video.",
         r"Von außen kommen die Transmission $\dot{Q}_{\mathrm{T}}$ mit der thermischen Masse und die Lüftungslast $\dot{Q}_{\mathrm{V}}$, die das Lüftungsvideo übergibt."),
        ("solar",
         r"Then there is solar radiation $\dot{Q}_{\mathrm{S}}$, which we reduce with the shading factor $F_{\mathrm{C}}$.",
         r"Dazu kommt die Sonneneinstrahlung $\dot{Q}_{\mathrm{S}}$, die wir mit dem Sonnenschutzfaktor $F_{\mathrm{C}}$ senken."),
        ("system",
         r"After that we size the system: the cooling load $\dot{Q}_{\mathrm{C}}$ becomes the airflow $\dot{V}$.",
         r"Danach legen wir das System aus: Aus der Kühllast $\dot{Q}_{\mathrm{C}}$ wird der Luftstrom $\dot{V}$."),
        ("strategie",
         r"At the end comes the summer strategy: lower the load first, then cool. The cooling demand $Q_{\mathrm{c}}$ goes on to the energy balance.",
         r"Am Ende steht die Sommerstrategie: erst die Last senken, dann kühlen. Der Kältebedarf $Q_{\mathrm{c}}$ geht weiter an die Energiebilanz."),
    ]
    TOPIC_ENDS = ("strategie",)

    HEADING = ("The roadmap of this video", "Der Fahrplan des Videos")
    STEPS = [
        {"key": "vergleich", "name": ("Heating, cooling", "Heizen, Kühlen"), "symbols": r"\dot{Q}_{\mathrm{H}},\;\dot{Q}_{\mathrm{C}}", "pictogram": "thermometer", "cues": [(2.2, "symbols")]},
        {"key": "intern", "name": ("Internal loads", "Interne Lasten"), "symbols": r"\dot{Q}_{\mathrm{i}}", "pictogram": "seated-worker", "cues": [(3.0, "symbols")]},
        {"key": "transmission", "name": ("Transmission", "Transmission"), "symbols": r"\dot{Q}_{\mathrm{T}},\;\dot{Q}_{\mathrm{V}}", "pictogram": "wall", "cues": [(2.0, "symbols"), (4.4, "receives")],
         "receives": [{"text": (r"←\;\text{Ventilation:}\;\dot{Q}_{\mathrm{V}}", r"←\;\text{Lüftung:}\;\dot{Q}_{\mathrm{V}}"), "color": "P_CYAN"}]},
        {"key": "solar", "name": ("Solar load", "Solare Last"), "symbols": r"\dot{Q}_{\mathrm{S}},\;F_{\mathrm{C}}", "pictogram": "sun", "cues": [(2.4, "symbols"), (4.6, "symbols")]},
        {"key": "system", "name": ("System sizing", "Auslegung"), "symbols": r"\dot{Q}_{\mathrm{C}},\;\dot{V}", "pictogram": "diffuser", "cues": [(2.7, "symbols"), (4.5, "symbols")]},
        {"key": "strategie", "name": ("Summer strategy", "Sommerstrategie"), "symbols": r"Q_{\mathrm{c}}", "pictogram": "exchanger", "cues": [(5.0, "symbols"), (6.2, "handovers")]},
    ]
    HANDOVERS = [
        {"text": (r"\to\;\text{Energy balance:}\;Q_{\mathrm{c}}", r"\to\;\text{Energiebilanz:}\;Q_{\mathrm{c}}"), "color": "P_CYAN"},
    ]
#endregion
