"""🧪 Prepare an exact-base scratch patch for updater completion."""

from difflib import unified_diff
from hashlib import sha256
import json
from pathlib import Path

ticket = Path(__file__).resolve().parent
repo = ticket.parents[6]
directory = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🏃️daemon/🔄️update")
code = directory / "🦀️.rs"
test = directory / "🧪️tests/🦀️.rs"
fixture = directory / "🧪️tests/🧫️completion.json"
preimages = {
    code: "0d65d52bbfebadb0dbb7a1ae7cc2fc61dac074f4368b31122fe49415e30d0398",
    test: "5e5a3f63d2f8d318961bd8c2ead401b5a8a32193a32c4484c9386a31d89ece41",
}
old = """        if self.installed().as_deref() == Some(digest) { return Check::Passed; }
        if let Some((wanted, receiver)) = &self.job {
            match receiver.try_recv() {
                Ok(outcome) => {
                    let wanted = wanted.clone();
                    self.job = None;
                    match outcome { Ok(()) => return Check::Passed, Err(failure) => { self.failed.insert(wanted, failure); } }
                }
                Err(_) => return Check::Failed { reason: "the native code is being prepared".to_owned(), again: true },
            }
        }
"""
new = """        if let Some((wanted, receiver)) = &self.job {
            let Ok(outcome) = receiver.try_recv() else {
                return Check::Failed { reason: "the native code is being prepared".to_owned(), again: true };
            };
            let wanted = wanted.clone();
            self.job = None;
            if let Err(failure) = outcome { self.failed.insert(wanted, failure); }
        }
        if self.installed().as_deref() == Some(digest) { return Check::Passed; }
"""


def read_inputs():
    """📌 Check exact original files from the local checkout."""
    before = {}
    for name, expected in preimages.items():
        path = repo / name
        raw = path.read_bytes()
        if path.is_symlink() or not path.resolve().is_relative_to(repo) or sha256(raw).hexdigest() != expected:
            raise ValueError(f"unowned or changed input {name}")
        before[name] = raw.decode()
    if (repo / fixture).exists() or (repo / fixture).is_symlink():
        raise ValueError("fixture path already occupied")
    return before | {fixture: ""}


def main():
    """📦 Assemble a patch and record its preimages without applying it."""
    before = read_inputs()
    if before[code].count(old) != 1:
        raise ValueError("unexpected updater check")
    after = {code: before[code].replace(old, new),
             test: before[test] + (ticket/"native-update-completion-test.rs.txt").read_text(),
             fixture: (ticket/"native-update-completion.json").read_text()}
    if before != read_inputs():
        raise ValueError("checkout changed during review")
    patch = "".join(line for name in after for line in unified_diff(
        before[name].splitlines(keepends=True), after[name].splitlines(keepends=True),
        fromfile=f"a/{name}" if before[name] else "/dev/null", tofile=f"b/{name}"))
    out = ticket / "🗑️generated/native-update-completion"
    out.mkdir(exist_ok=True)
    metadata = {"patchSha256":sha256(patch.encode()).hexdigest(),"compiled":False,
                "preimages":{str(name):preimages.get(name) for name in after}}
    for name, value in (("overlay.patch",patch),("preimages.json",json.dumps(metadata,ensure_ascii=False))):
        with (out / name).open("x", encoding="utf-8") as file:
            file.write(value)
    print(json.dumps(metadata,ensure_ascii=False))


if __name__ == "__main__":
    main()
