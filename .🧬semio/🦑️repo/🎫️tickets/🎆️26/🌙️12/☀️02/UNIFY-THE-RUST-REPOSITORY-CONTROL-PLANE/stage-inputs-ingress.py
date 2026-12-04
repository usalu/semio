"""📥️ Stage the maintained public inputs fixture's finite physical source closure."""
from pathlib import Path
import json, re, subprocess, sys

ticket = Path(__file__).resolve().parent
source, volume, packages = map(Path, sys.argv[1:4])
library = '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
entries = [library + x for x in [
 '🧪️testing/🧫️private-repository/🟦️.ts', '⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/🟦️.ts',
 '🏗️build/🕸️graph/🟦️.ts', '🏗️build/🕸️graph/🚪️admission/🟦️.ts', '🏗️build/🧭️invocation/🟦️.ts',
 '🏗️build/🧮️task-model/📥️declared-inputs/🧪️tests/🔣️.json', '🏗️build/🔬️test-file/🔣️.json',
 '🏗️build/📜️script.ts', '🏗️build/🔧️tools/🧶️nx/🚀️launch/🟦️.ts', '🏗️build/🔧️tools/🐙️semio/🔌️backend/🟦️.ts']]
entries += ['🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts',
 '🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🗂️registry/🔣️.json',
 '🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/📦️workspaces/🧬️schema/🔣️.json', 'package.json', '📋️project.json']
door = (ticket / 'input-fixture-door.ts').read_text()
entries += [library + x for x in re.findall(r'from\(library\+"/([^\"]+)"\)', door) if (source / library / x).is_file()]
materials = json.loads((source / library / '🏗️build/🕸️graph/🔐️authority/📋️sources/🔣️.json').read_bytes())
entries += [library + x for x in materials['graphSelf'] + materials['graphAdditional']]
entries += [library + '🏗️build/🧬️schema/📣️publication.json']
result = subprocess.run([sys.executable, str(ticket/'stage-physical-release-fixture.py'), str(source), str(volume), str(packages), *entries], check=True, text=True, capture_output=True)
stage = Path(json.loads(result.stdout)['root'])
modules = stage / 'node_modules'
modules.mkdir(exist_ok=True)
for package in packages.iterdir():
    target = modules / package.name
    if package.name.startswith('@') and package.is_dir():
        target.mkdir(exist_ok=True)
        for child in package.iterdir():
            link = target / child.name
            if not link.exists() and not link.is_symlink():
                link.symlink_to(child, target_is_directory=child.is_dir())
    elif not target.exists() and not target.is_symlink():
        target.symlink_to(package, target_is_directory=package.is_dir())
print(result.stdout, end='')
