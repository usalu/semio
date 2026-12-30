"""🧪 Run actual Pack receiving tests against the pinned native graph."""
import json
import os
from pathlib import Path
import subprocess

if "root" not in globals():
    ticket = Path(__file__).parent
    runner = (ticket / "🐍️verify-context-native-progress.py").read_text().replace('"🐍️verify-brep-source-test.py"', '"🐍️verify-pack-record-checkpoint.py"')
    os.sys.argv = [str(ticket / "🐍️verify-context-native-progress.py"), "--brep-source"]
    exec(compile(runner, str(ticket / "🐍️verify-context-native-progress.py"), "exec"))
else:
    fp = by_alias["semio_framework_pack_record_retained"]
    metadata, dependencies, _ = graph[fp]
    command = ["rustc", "--edition=2021", "--test", "--crate-name", "pack_record_checkpoint", str(source(fp)), "-L", f"dependency={deps}", "-L", f"dependency={out}"]
    for feature in json.loads(metadata["features"]):
        command += ["--cfg", f'feature="{feature}"']
    for alias, dependency in dependencies:
        artifact = rebuilt.get(dependency) or cached(dependency)
        command += ["--extern", f"{alias}={artifact}"]
        if dependency not in rebuilt and artifact.with_suffix(".rmeta").is_file(): command += ["--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]
    candidates = list(build.glob("semio-framework-value-testing-effect-bank/*/fingerprint/lib-*.json"))
    bank = next(candidate for candidate in candidates if any(alias == "semio_framework_value_control_contract" and index[identity] == by_alias[alias] for _, alias, _, identity in json.loads(candidate.read_text())["deps"]))
    extra = {"semio_framework_value_testing_effect_bank": bank,
             "semio_framework_value_testing_allocator": build / "semio-framework-value-testing-allocator/dc30adcd81f8eed5/fingerprint/lib-semio_framework_value_testing_allocator.json",
             "semio_framework_trace_memory_testing": build / "semio-framework-trace-memory-testing/45a375f6f40e18c1/fingerprint/lib-semio_framework_trace_memory_testing.json"}
    for alias in ("semio_framework_pack_record", "semio_framework_trace", "serde_json"):
        extra[alias] = by_alias[alias]
    for alias, dependency in extra.items():
        artifact = rebuilt.get(dependency) or cached(dependency)
        command += ["--extern", f"{alias}={artifact}"]
        if dependency not in rebuilt and artifact.with_suffix(".rmeta").is_file(): command += ["--extern", f"{alias}={artifact.with_suffix('.rmeta')}"]
    binary = out / "pack-record-checkpoint"
    subprocess.run([*command, "-o", str(binary)], check=True)
    for name in ("record_checkpoint_refusal_is_distinct_from_denial_and_resumes", "original_record_receiving_preserves_null_attempt_work_without_phantom_native_bytes"):
        subprocess.run([str(binary), name, "--nocapture"], check=True)
