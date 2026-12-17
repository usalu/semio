from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
overlay = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b")
previous = root / "🗑️generated" / "ingress-payload-close"
out = root / "🗑️generated" / "native-paste-fault-close"
out.mkdir(exist_ok=True)
entries = []

def insert(source, target, needle, body):
    before = source.read_bytes()
    text = before.decode()
    assert text.count(needle) == 1
    candidate = text.replace(needle, body + needle).encode()
    (out / target).write_bytes(candidate)
    entries.append({"file": target, "preimage": hashlib.sha256(before).hexdigest(),
                    "candidate": hashlib.sha256(candidate).hexdigest()})

json = overlay / "🧰️framework/🔨️modules/🎒️pack/🔤️json/🔤️lexer/source-spans.rs"
insert(json, "source-spans.rs", "impl From<ValueError> for JsonSpanFailure", """impl semio_framework_value::retirement::RetireOwned for JsonSpanFailure {
    type RetirementCursor = <JsonError as semio_framework_value::retirement::RetireOwned>::RetirementCursor;

    fn retirement_ready(&self) -> bool {
        use semio_framework_value::retirement::RetireOwned;
        self.error.retirement_ready()
    }

    fn retirement_seed(self) -> Self::RetirementCursor {
        use semio_framework_value::retirement::RetireOwned;
        self.error.retirement_seed()
    }

    fn retirement_birth_bytes(&self) -> Option<usize> {
        self.retirement_ready().then_some(size_of::<Self::RetirementCursor>())
    }

    fn controlled_retirement_supported() -> bool { true }
}

""")

insert(previous / "action-packet.rs", "action-packet.rs", "impl ActionPacketFailure", """impl semio_framework_value::retirement::RetireOwned for ActionPacketFailure {
    type RetirementCursor = <ValueError as semio_framework_value::retirement::RetireOwned>::RetirementCursor;

    fn retirement_ready(&self) -> bool {
        use semio_framework_value::retirement::RetireOwned;
        match self {
            Self::Value(error) => error.retirement_ready(),
            Self::Packet(error) => error.retirement_ready(),
        }
    }

    fn retirement_seed(self) -> Self::RetirementCursor {
        use semio_framework_value::retirement::RetireOwned;
        match self {
            Self::Value(error) => error.retirement_seed(),
            Self::Packet(error) => error.retirement_seed(),
        }
    }

    fn retirement_birth_bytes(&self) -> Option<usize> {
        self.retirement_ready().then_some(size_of::<Self::RetirementCursor>())
    }

    fn controlled_retirement_supported() -> bool { true }
}

""")

from json import dumps
(out / "retirement.json").write_text(dumps(entries, indent=2) + "\n")
print(entries)
