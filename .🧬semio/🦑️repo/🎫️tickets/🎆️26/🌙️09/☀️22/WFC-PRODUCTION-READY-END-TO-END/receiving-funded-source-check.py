from pathlib import Path
root=Path(__file__).resolve().parents[7]
p=root/"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🛬️receiving/🦀️.rs"
s=p.read_text();i=s.index("impl FieldProjectionSource for OriginalReceivingPrimary{");block=s[i:s.index("\n}",i)]
for name in ("projection_requires_funding", "projection_view_funded", "projection_key_view_funded"):
 assert "fn "+name in block,name
assert "effect.funds(" in s and "effect.performed(1)" in s
print("Receiving projection provides funded original-effect entry points")
