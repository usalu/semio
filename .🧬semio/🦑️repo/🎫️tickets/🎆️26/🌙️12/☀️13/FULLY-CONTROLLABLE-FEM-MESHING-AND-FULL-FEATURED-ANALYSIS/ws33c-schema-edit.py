"""ws33c: adds adaptive.singularReach and adaptive.passGrowth to the structure and both JSON schemas of 2D and 3D."""
import re, sys
ROOT = "C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
SUB = "🏅️standards/🔖️1/🪆️subsets/🌐️any"
def prop(name, en, de, den, dde, lo, hi, default, step, order):
    return f'''        "{name}": {{
          "type": "number",
          "format": "double",
          "minimum": {lo},
          "maximum": {hi},
          "default": {default},
          "x-semio-ui": {{
            "widget": "stepper",
            "role": "value",
            "label": {{
              "en": "{en}",
              "de": "{de}"
            }},
            "description": {{
              "en": "{den}",
              "de": "{dde}"
            }},
            "step": {step},
            "precision": 1,
            "group": "mesh",
            "order": {order}
          }}
        }}'''
reach = prop("singularReach", "Singularity reach", "Singularitätsreichweite", "Elements within this many of their own edges of a point load, point support or re-entrant corner stay out of the error measure and keep their size.", "Elemente innerhalb dieser Zahl eigener Kantenlängen um eine Punktlast, ein Punktlager oder eine einspringende Ecke bleiben ausserhalb der Fehlermessung und behalten ihre Grösse.", "0.5", "10.0", "2.0", "0.5", 40)
growth = prop("passGrowth", "Pass growth", "Durchlaufzuwachs", "A refinement pass is cut at this multiple of the elements its size demands predict.", "Ein Verfeinerungsdurchlauf wird bei diesem Vielfachen der vorhergesagten Elementzahl abgeschnitten.", "1.0", "64.0", "4.0", "0.5", 50)
for dim in ["◻️2d", "🧊️3d"]:
    for rel in ["🧬️schema/🔣️.json", "🧬️schema/📸️snapshot/🔣️.json"]:
        p = f"{ROOT}/{dim}/{SUB}/{rel}"
        s = open(p, encoding="utf-8").read()
        if "passGrowth" in s: continue
        i = s.index('"FemAdaptiveSettings": {')
        j = s.index('"maxIterations": {', i)
        k = s.index('\n        }\n      },\n      "x-semio-ui"', j)
        assert k > j
        s = s[:k] + "\n        }," + "\n" + reach + ",\n" + growth + s[k + len("\n        }"):]
        open(p, "w", encoding="utf-8").write(s)
