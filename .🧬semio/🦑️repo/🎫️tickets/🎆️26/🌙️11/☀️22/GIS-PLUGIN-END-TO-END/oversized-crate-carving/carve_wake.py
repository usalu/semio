import sys, re
sys.path.insert(0, ".")
from carve_lib import *

H = ROOT + "/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake"
RELH = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔔️wake"
ROOTN, DRVN, WAKEN = "semio-plugin-host-wake-root", "semio-plugin-host-wake-driver", "semio-plugin-host-wake"

wake = read(H + "/🦀️.rs")
pol = read(H + "/📃️policy/🦀️.rs")
op = read(H + "/📃️policy/📥️operation/🦀️.rs")
rt = read(H + "/🎟️root/🦀️.rs")

g = re.search(r"#\[derive\(Clone,Copy,Debug,PartialEq,Eq\)\]\npub struct GuestRelayWakeTurnGrant\{[^\n]*\n", wake).group(0)
a = wake.index("//#region 🔀️PostTurnRelay"); b = wake.index("//#endregion 🔀️PostTurnRelay") + len("//#endregion 🔀️PostTurnRelay\n")
relay = wake[a:b]
wake = wake.replace(g, "", 1).replace(relay, "", 1)
a = op.index("#[derive(Debug,semio_framework_value_derive::RetireOwned)]\n#[value(crate=\"::semio_framework_value\",send_only)]\npub struct GuestRelayAdmissionFailure")
b = op.index("impl From<semio_framework_job::OriginalTurnFailure> for GuestRelayAdmissionFailure")
b = op.index("\n", b) + 1
failure = op[a:b]
op = op.replace(failure, "pub use semio_plugin_host_wake_root::GuestRelayAdmissionFailure;\n", 1)
assert "crate::GuestRelayAdmissionFailure" in rt
rt = rt.replace("crate::GuestRelayAdmissionFailure", "GuestRelayAdmissionFailure")
rt = rt.rstrip("\n") + "\n\n" + g + "\n" + relay + "\n" + failure
write(H + "/🎟️root/🦀️.rs", rt)

def sub(s, a, b, n=None):
    assert s.count(a) >= 1, a
    return s.replace(a, b)
pol = sub(pol, "use crate::GuestRelayWakeReceiptReceiver;", "use semio_plugin_host_wake_root::{GuestRelayOriginalRoot,GuestRelayWakeReceiptReceiver,GuestRelayWakeReceipt,GuestRelayWakeTurnGrant};")
pol = pol.replace("super::GuestRelayOriginalRoot", "GuestRelayOriginalRoot").replace("super::GuestRelayWakeTurnGrant", "GuestRelayWakeTurnGrant").replace("crate::GuestRelayWakeReceipt", "GuestRelayWakeReceipt")
assert "super::GuestRelay" not in pol and "crate::GuestRelayWake" not in pol
op = sub(op, "super::super::GuestRelayRootPolicy", "semio_plugin_host_wake_policy::GuestRelayRootPolicy")
write(H + "/📃️policy/🦀️.rs", pol)
write(H + "/📃️policy/📥️operation/🦀️.rs", op)

m = re.search(r"#\[path=\"🎟️root/🦀️.rs\"\]\nmod original_root;\npub use original_root::\{[^}]*\};\n", wake).group(0)
wake = wake.replace(m, "pub use semio_plugin_host_wake_root::{GuestRelayRootPolicy,GuestRelayOriginalRoot,GuestRelayWakeTurnGrant,GuestRelayWakeReceipt,GuestRelayWakeReceiptReceiver};\n", 1)
m = re.search(r"#\[path=\"📃️policy/🦀️.rs\"\]\nmod driver_policy;\npub use driver_policy::\{", wake).group(0)
wake = wake.replace(m, "pub use semio_plugin_host_wake_driver::{", 1)
write(H + "/🦀️.rs", wake)

wm = read(H + "/📦️packages/🦀️rust/Cargo.toml")
def plus(t):
    return re.sub(r'path = "((?:\.\./)+)', lambda x: 'path = "../' + x.group(1), t)
lib_fix = lambda t: re.sub(r'(\[lib\]\npath = )"[^"]+"', r'\1"../../🦀️.rs"', t)

head = wm[:wm.index("[dependencies]")]
body = wm[wm.index("[dependencies]"):]
body = body[:body.index("[[test]]")] if "[[test]]" in body else body
dm = head.replace('workspace = "../../../../../../../../.."', 'workspace = "../../../../../../../../../.."').replace(f'name = "{WAKEN}"', f'name = "{DRVN}"').replace('id = "os-plugin-host-wake"', 'id = "os-plugin-host-wake-driver"').replace('description = "Original wake currency: the exclusive wake checkout, the embedding root and the driver policy"', 'description = "Original wake driver policy: the driver, its operation caps and the guest escrow ledgers"')
dm = lib_fix(dm) + plus(body)
dm = dm.replace(f'semio-plugin-host-wake-policy = {{ path = "../../../🎟️root/📃️policy/📦️packages/🦀️rust" }}', f'semio-plugin-host-wake-policy = {{ path = "../../../🎟️root/📃️policy/📦️packages/🦀️rust" }}\n{ROOTN} = {{ path = "../../../🎟️root/📦️packages/🦀️rust" }}')
assert ROOTN in dm, "policy dep path form"
write(H + "/📃️policy/📦️packages/🦀️rust/Cargo.toml", dm.rstrip("\n") + "\n")

dep_lines = [l for l in body.split("\n") if re.match(r"(semio-framework-value|semio-framework-value-derive|semio-framework-actor|semio-framework-job|semio-plugin-host-wake-policy) = ", l)]
rm = head.replace('workspace = "../../../../../../../../.."', 'workspace = "../../../../../../../../../.."').replace(f'name = "{WAKEN}"', f'name = "{ROOTN}"').replace('id = "os-plugin-host-wake"', 'id = "os-plugin-host-wake-root"').replace('description = "Original wake currency: the exclusive wake checkout, the embedding root and the driver policy"', 'description = "Original wake embedding root: the exclusive root, the receipt vocabulary and the admission failure"')
rm = lib_fix(rm) + "[dependencies]\n" + "\n".join(plus(l) for l in dep_lines) + "\n"
rm = rm.replace("semio-plugin-host-wake-policy = { path = \"../../../../🎟️root", "X")
write(H + "/🎟️root/📦️packages/🦀️rust/Cargo.toml", rm)

wm = wm.replace("[dependencies]\n", f'[dependencies]\n{ROOTN} = {{ path = "../../🎟️root/📦️packages/🦀️rust" }}\n{DRVN} = {{ path = "../../📃️policy/📦️packages/🦀️rust" }}\n', 1)
write(H + "/📦️packages/🦀️rust/Cargo.toml", wm)

rd = RELH + "/🎟️root/📦️packages/🦀️rust"
dd = RELH + "/📃️policy/📦️packages/🦀️rust"
new = {ROOTN: (rd, manifest_deps(H + "/🎟️root/📦️packages/🦀️rust/Cargo.toml")), DRVN: (dd, manifest_deps(H + "/📃️policy/📦️packages/🦀️rust/Cargo.toml"))}
register_new(new, {WAKEN: [ROOTN, DRVN]}, WAKEN, RELH + "/📦️packages/🦀️rust")
print("wake ok")
