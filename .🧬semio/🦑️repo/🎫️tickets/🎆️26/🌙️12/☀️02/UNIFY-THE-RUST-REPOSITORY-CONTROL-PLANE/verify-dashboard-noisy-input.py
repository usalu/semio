"""🧪️ Runs paired private PTY checks of the standalone Dashboard before and after the output turn bound."""
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
checkout=Path.cwd()
fixture=checkout/"🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧭️journeys/📦️packages/🦀️rust"
runtime=next((checkout/".cache/b/t/m/bun").glob("*/bun"))
driver, before, after=(Path(arg).resolve() for arg in sys.argv[1:4])
artifact=generated/"noisy"
result={"before":[],"after":[]}
for repetition in range(3):
    for name,binary in (("before",before),("after",after)):
        env=dict(os.environ,CARGO_MANIFEST_DIR=str(fixture),SEMIO_WORKSPACE_ROOT=str(checkout),
                 SEMIO_TEST_CLI=str(binary),SEMIO_TEST_ARTIFACT_DIR=str(artifact),
                 PATH=str(runtime.parent)+os.pathsep+os.environ.get("PATH",""))
        execution=subprocess.run([driver,"noisy_task_output_keeps_keyboard_navigation_and_stop_responsive","--exact","--nocapture"],
                                 env=env,cwd=checkout,capture_output=True,text=True,timeout=45)
        response=execution.stdout+execution.stderr
        (artifact/f"{name}-{repetition}.log").write_text(response)
        assert execution.returncode==0,response
        samples={}
        for locale,key,stop in re.findall(r"(en|de) noisy output navigation (\S+), exact cancellation (\S+)",response):
            def milliseconds(value):
                match=re.fullmatch(r"([0-9.]+)(ns|µs|ms|s)",value)
                return float(match[1])*{"ns":0.000001,"µs":0.001,"ms":1,"s":1000}[match[2]]
            samples[locale]={"navigationMs":milliseconds(key),"stopMs":milliseconds(stop)}
        assert set(samples)=={"en","de"},response
        result[name].append(samples)
summaries={name:{locale:{field:statistics.median(sample[locale][field] for sample in samples) for field in ("navigationMs","stopMs")}
                 for locale in ("en","de")} for name,samples in result.items()}
print(json.dumps({"samples":result,"medians":summaries},indent=2))
