"""🧪 Check the Demonstrator-only linker selection without compiling dependencies."""
import importlib.util
from pathlib import Path
from unittest.mock import patch

ticket = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("demo_wrapper", ticket / "native-demo-descriptor-rustc.py")
wrapper = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wrapper)

base = ["rustc", "--test", "--crate-name", "semio_hub_demonstrator_component"]
with patch.object(wrapper.sys, "platform", "darwin"):
    assert wrapper.selected(base, "semio-hub-demonstrator-component")
    assert not wrapper.selected(base, "semio-hub-process-component")
    assert not wrapper.selected(["rustc", "--crate-name", "semio_hub_demonstrator_component"], "semio-hub-demonstrator-component")
    assert not wrapper.selected(["rustc", "--test", "--crate-name", "semio_hub_process_component"], "semio-hub-demonstrator-component")
with patch.object(wrapper.sys, "platform", "linux"):
    assert not wrapper.selected(base, "semio-hub-demonstrator-component")
assert wrapper.root_flags() == ["-C", "strip=none", "-C", "link-arg=-S"]
with patch.object(wrapper.sys, "platform", "darwin"), patch.dict(wrapper.os.environ, {"CARGO_PKG_NAME": "semio-hub-demonstrator-component"}), patch.object(wrapper, "compatible", return_value=None), patch.object(wrapper.os, "execv") as fallback:
    wrapper.main(base)
    assert fallback.call_args.args[1] == [str(ticket / "native-acceptance-rustc.sh"), *base]
with patch.object(wrapper.sys, "platform", "darwin"), patch.dict(wrapper.os.environ, {"CARGO_PKG_NAME": "unrelated"}), patch.object(wrapper, "compatible") as probe, patch.object(wrapper.os, "execv") as fallback:
    wrapper.main(base)
    probe.assert_not_called()
    fallback.assert_called_once()
print("Demonstrator root test selection and exact flags passed")
