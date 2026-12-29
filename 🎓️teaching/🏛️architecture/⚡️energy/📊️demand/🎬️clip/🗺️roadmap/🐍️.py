"""🗺️ Energy-balance roadmap — the Fahrplan that opens the Energiebilanz video, ahead of the balance chapter.

Seven cards light up in the order of the chapters; the first card receives the heating and cooling demand from the two earlier videos.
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
    """🗺️ Roadmap of the energy-balance video as seven cards in chapter order, with the heating and cooling demand coming in."""

    NARRATION = [
        ("intro",
         "In this video we complete the energy balance of a building. It takes us seven steps.",
         "In diesem Video rechnen wir die Energiebilanz eines Gebäudes zu Ende. Dafür gehen wir sieben Schritte."),
        ("bilanz",
         r"First we set up the balance, with the heating demand $Q_{\mathrm{h}}$ and the cooling demand $Q_{\mathrm{c}}$ from the videos on heating and cooling.",
         r"Zuerst stellen wir die Bilanz auf: mit dem Heizwärmebedarf $Q_{\mathrm{h}}$ und dem Kältebedarf $Q_{\mathrm{c}}$ aus den Videos zu Heizung und Kühlung."),
        ("regelwerk",
         "Then we clarify which rules and which climate we calculate with: monthly balances and the degree-day figure $G_{t,20/15}$.",
         "Dann klären wir, nach welchen Regeln und mit welchem Klima gerechnet wird: in Monatsbilanzen und mit der Gradtagszahl $G_{t,20/15}$."),
        ("leistung",
         r"After that we separate two quantities that sound alike: the heating load $\dot{Q}_{\mathrm{H}}$ is a power, the demand $Q_{\mathrm{h}}$ is an energy.",
         r"Danach trennen wir zwei Größen, die sich ähnlich anhören: Die Heizlast $\dot{Q}_{\mathrm{H}}$ ist eine Leistung, der Bedarf $Q_{\mathrm{h}}$ eine Energie."),
        ("anlage",
         r"From the room we move on to the plant. The system expenditure figure $e_{E}$ turns useful energy into final energy $Q_{\mathrm{E}}$.",
         r"Vom Raum gehen wir weiter zur Anlage. Mit der Anlagenaufwandszahl $e_{E}$ wird aus der Nutzenergie die Endenergie $Q_{\mathrm{E}}$."),
        ("primaer",
         r"The factor $f_{\mathrm{P}}$ takes us one step further, from final energy to primary energy $Q_{\mathrm{P}}$.",
         r"Der Faktor $f_{\mathrm{P}}$ führt uns noch einen Schritt weiter, von der Endenergie zur Primärenergie $Q_{\mathrm{P}}$."),
        ("ausweis",
         "This result appears in the energy certificate, which places a building in an efficiency class.",
         "Dieses Ergebnis steht im Energieausweis, der ein Gebäude in eine Effizienzklasse einordnet."),
        ("praxis",
         "Finally we compare theory and practice, because a calculated demand is not yet a measured consumption.",
         "Zuletzt vergleichen wir Theorie und Praxis, denn ein berechneter Bedarf ist noch kein gemessener Verbrauch."),
    ]
    TOPIC_ENDS = ("intro",)

    HEADING = ("The roadmap of this video", "Der Fahrplan des Videos")
    STEPS = [
        {"key": "bilanz", "name": ("Balance", "Bilanz"), "symbols": r"Q_{\mathrm{h}},\;Q_{\mathrm{c}}", "pictogram": "balance",
         "receives": [{"text": (r"←\;\text{Heating:}\;Q_{\mathrm{h}}", r"←\;\text{Heizung:}\;Q_{\mathrm{h}}"), "color": "P_ORANGE"},
                      {"text": (r"←\;\text{Cooling:}\;Q_{\mathrm{c}}", r"←\;\text{Kühlung:}\;Q_{\mathrm{c}}"), "color": "P_CYAN"}]},
        {"key": "regelwerk", "name": ("Climate", "Klima"), "symbols": r"\theta_{\mathrm{e}},\;G_{t,20/15}", "pictogram": "thermometer"},
        {"key": "leistung", "name": ("Load", "Leistung"), "symbols": r"\dot{Q}_{\mathrm{H}},\;Q_{\mathrm{h}}", "pictogram": "bars"},
        {"key": "anlage", "name": ("Final energy", "Endenergie"), "symbols": r"e_{E},\;Q_{\mathrm{E}}", "pictogram": "meter"},
        {"key": "primaer", "name": ("Primary energy", "Primärenergie"), "symbols": r"f_{\mathrm{P}},\;Q_{\mathrm{P}}", "pictogram": "factory"},
        {"key": "ausweis", "name": ("Label", "Ausweis"), "symbols": r"\mathrm{A}+\;\to\;\mathrm{H}", "pictogram": "label"},
        {"key": "praxis", "name": ("Practice", "Praxis"), "symbols": (r"Q_{\mathrm{calc}},\;Q_{\mathrm{meas}}", r"Q_{\mathrm{ber}},\;Q_{\mathrm{mess}}"), "pictogram": "valve"},
    ]
#endregion
