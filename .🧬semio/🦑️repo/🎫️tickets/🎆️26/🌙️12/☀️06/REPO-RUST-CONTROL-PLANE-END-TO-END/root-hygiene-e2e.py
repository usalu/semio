"""Check the built repo binary on temporary roots using Python's policy oracle."""

import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unicodedata


def main():
    binary = Path(sys.argv[1]).resolve(strict=True)
    workspace = Path.cwd()
    owner = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/✅️verify"
    policy = json.loads((owner / "🧹️root-hygiene/🔣️.json").read_text(encoding="utf-8"))
    messages = json.loads((owner / "📖️texts/🔣️.json").read_text(encoding="utf-8"))["messages"]
    staging = Path(__file__).parent / "🗑️generated"
    staging.mkdir(exist_ok=True)
    normalize = lambda name: unicodedata.normalize("NFC", name)
    allowed = {normalize(name) for name in policy["allowed"] + policy["machineState"]}
    patterns = [re.compile(pattern) for pattern in policy["machineStatePatterns"]]
    environment = dict(os.environ, SEMIO_REPO_PROFILE="1")

    with tempfile.TemporaryDirectory(dir=staging, prefix="hygiene-") as directory:
        root = Path(directory)

        def run(*arguments):
            return subprocess.run(
                [str(binary), f"--repo={root}", *arguments],
                env=environment,
                capture_output=True,
                encoding="utf-8",
                timeout=15,
            )

        def verify(language):
            names = [entry.name for entry in root.iterdir()]
            breaches = sorted(
                (name for name in names if normalize(name) not in allowed
                 and not any(pattern.fullmatch(normalize(name)) for pattern in patterns)),
                key=lambda name: name.encode("utf-16-be"),
            )
            result = run("verify", "root-hygiene", f"--language={language}")
            assert result.returncode == bool(breaches), (result.returncode, result.stderr)
            assert "door.runtime" not in result.stderr and "spawn.bun" not in result.stderr, result.stderr
            if breaches:
                expected = [
                    messages["root-hygiene.unexpected-entry"][language].replace("{name}", name)
                    for name in breaches
                ]
                expected.append(messages["root-hygiene.breach"][language].replace("{breaches}", str(len(breaches))))
                observed = [line for line in result.stderr.splitlines() if line.startswith("[verify root-hygiene]")]
                assert observed == expected, (observed, expected)
                assert not result.stdout, result.stdout
            else:
                expected = messages["root-hygiene.clean"][language].replace("{entries}", str(len(names)))
                assert result.stdout.splitlines() == [expected], result.stdout

        for name in ["README.md", "Cargo.toml", ".1111111"]:
            (root / name).touch()
        verify("en")
        verify("de")

        for name in ["err.txt", "tree", "\U00010000", "\ue000"]:
            (root / name).touch()
        verify("en")
        verify("de")

        for language in ["en", "de"]:
            help_page = run("--language", language, "verify", "root-hygiene", "--help")
            assert help_page.returncode == 0, help_page.stderr
            assert help_page.stdout.splitlines() == [messages["root-hygiene.usage"][language]], help_page.stdout
        invalid = run("verify", "root-hygiene", "--unexpected", "--language=en")
        assert invalid.returncode == 2, invalid
        assert messages["root-hygiene.usage"]["en"] in invalid.stderr, invalid.stderr

    print("Native repo root hygiene passed 7 end-to-end invocations.")


if __name__ == "__main__":
    main()
