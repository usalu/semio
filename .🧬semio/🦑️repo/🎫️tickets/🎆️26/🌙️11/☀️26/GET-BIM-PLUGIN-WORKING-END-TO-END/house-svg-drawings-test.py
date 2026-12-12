import runpy
import xml.etree.ElementTree as ET
from pathlib import Path

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
reference = generated / "acceptance-1796802184244-64b136ad" / "Family-House.svg"
inspect = runpy.run_path(str(ticket / "bim-house-single-format-oracle.py"))["inspect"]
output = generated / "house-content-preview"
ET.register_namespace("", "http://www.w3.org/2000/svg")

def drop_section(svg):
    svg.remove(next(view for view in svg if view.get("data-view") == "v-section-b"))

def change_plan_scale(svg):
    next(view for view in svg if view.get("data-view") == "v-plan-st-ground").set("data-scale", "50")

inspect("svg", reference)
for name, mutate, reason in (("missing-house-section", drop_section, "authored House views"),
                             ("wrong-house-plan-scale", change_plan_scale, "authored scale")):
    svg = ET.parse(reference)
    mutate(svg.getroot())
    control = output / f"{name}.svg"
    svg.write(control, encoding="utf-8")
    try:
        inspect("svg", control)
    except AssertionError as error:
        assert reason in str(error), (name, error)
    else:
        raise AssertionError(f"House SVG checker accepted {name}")
print("Retained House passed; missing section and incorrect plan scale were rejected.")
