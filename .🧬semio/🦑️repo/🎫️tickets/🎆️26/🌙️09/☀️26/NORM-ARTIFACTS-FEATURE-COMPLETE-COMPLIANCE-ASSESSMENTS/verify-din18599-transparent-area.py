import json
from pathlib import Path
import numpy as np

vectors = json.loads(Path(__file__).with_name("din18599-transparent-area-vectors.json").read_text())
for case in vectors["cases"]:
    factors = np.array([case[key] for key in ("area", "irradiation", "g", "fc", "ratio")])
    np.testing.assert_allclose(np.prod(factors), case["gain"], rtol=0, atol=1e-12, err_msg=case["id"])
print(f"{len(vectors['cases'])} isolated solar-gain witness cases passed")
