"""🏐️ Check directed demo flights using the volleyball SciPy force-model oracle."""
import json
import runpy
import subprocess
from pathlib import Path

import numpy as np
from scipy.integrate import solve_ivp

root = Path.cwd()
volleyball = next((root / "🎓️teaching").glob("*volleyball"))
oracle = runpy.run_path(str(next(volleyball.glob("*tests/*ball-flight/🐍️.py"))))
demo = next(volleyball.rglob("*technique-demo/🟦️.ts"))
catalog = next(volleyball.rglob("*catalogs/🟦️.ts"))
ball = next(volleyball.glob("*modules/*ball/🟦️.ts"))
script = f"""
import {{techniqueTimeline}} from {json.dumps(str(demo))};
import {{loadTechniques}} from {json.dumps(str(catalog))};
import {{createWake}} from {json.dumps(str(ball))};
for(const t of await loadTechniques()) if(/spike-|quick|high-outside/.test(t.id)) for(const d of t.discipline) {{
  const tl=techniqueTimeline(t,d), meet=tl.events[0].timeS;
  const keys=tl.ball.keys.filter(k=>k.timeS >= meet && k.velocity);
  const leaving=keys.filter(k=>Math.abs(k.timeS-meet)<1e-8).at(-1);
  console.log(JSON.stringify([t.id,d,createWake(11),leaving,keys.at(-1),tl.ball.radiusM]));
}}
"""
data = subprocess.check_output(["repo", "tools", "exec", "bun", "--", "-e", script], text=True)
models = oracle["models"]()
for line in data.splitlines():
    if not line.startswith('["'):
        continue
    name, discipline, wake, first, last, radius = json.loads(line)
    state = [first[key][axis] for key in ["position", "velocity", "angularVelocity"] for axis in "xyz"]
    state.extend([wake["phase1"], wake["phase2"]])
    model = models["fivb-" + discipline]
    force = oracle["rhs_factory"](model, oracle["RHO"], np.zeros(3), wake["vertical"])
    def ground(t, y):
        return y[1] - radius
    def net(t, y):
        return y[0]
    flight = solve_ivp(force, (0, last["timeS"] - first["timeS"]), state, method="DOP853",
                       rtol=1e-10, atol=1e-12, events=[ground, net], dense_output=True)
    if name.startswith("set-"):
        end = flight.y[:3, -1]
        assert np.linalg.norm(end - [last["position"][a] for a in "xyz"]) < 0.003
        print(name, discipline, "hitter", np.round(end, 3))
    else:
        end = flight.y_events[0][0][:3]
        clearance = flight.y_events[1][0][1] - radius - 2.43
        assert clearance > 0 and 3 < end[0] < (8 if discipline == "beach" else 9)
        assert abs(end[2]+3.4) < 0.7 if name.endswith("line") else 1 < end[2] < 4
        print(name, discipline, "ground", np.round(end, 3), "clearance", round(clearance, 3))
