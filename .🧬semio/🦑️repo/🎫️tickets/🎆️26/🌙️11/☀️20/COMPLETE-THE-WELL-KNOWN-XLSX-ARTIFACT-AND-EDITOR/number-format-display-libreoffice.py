import csv
import json
import os
import subprocess
import sys
import zipfile
from pathlib import Path
from xml.sax.saxutils import quoteattr

root = Path(__file__).resolve().parents[7]
fixture_dir = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format'
observe = '--observe' in sys.argv[1:]
inputs = [arg for arg in sys.argv[1:] if arg != '--observe']
fixture = Path(inputs[0]) if inputs else fixture_dir / '📊️display.json'
cases = json.loads(fixture.read_text(encoding="utf-8"))['cases']
out = Path(__file__).parent / '🗑️generated' / 'number-format-display'
out.mkdir(parents=True, exist_ok=True)
source = out / 'display.xlsx'
rows = ''.join(f'<row r="{i}"><c r="A{i}" s="{i}"><v>{case["value"]}</v></c></row>' for i, case in enumerate(cases, 1))
for lang, locale in [('en', 'en-US'), ('de', 'de-DE')]:
    locale_code = '409' if lang == 'en' else '407'
    formats = ''.join(f'<numFmt numFmtId="{164+i}" formatCode={quoteattr(f"[$-{locale_code}]" + case["formatCode"])}/>' for i, case in enumerate(cases))
    local_xfs = '<xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/>' + ''.join(f'<xf numFmtId="{164+i}" fontId="0" fillId="0" borderId="0" xfId="0" applyNumberFormat="1"/>' for i, case in enumerate(cases))
    local_styles = f'<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="{len(cases)}">{formats}</numFmts><fonts count="1"><font/></fonts><fills count="1"><fill/></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="{len(cases)+1}">{local_xfs}</cellXfs></styleSheet>'
    with zipfile.ZipFile(fixture_dir / 'openpyxl.xlsx') as old, zipfile.ZipFile(source, 'w', zipfile.ZIP_DEFLATED) as new:
        for name in old.namelist():
            data = old.read(name)
            if name == 'xl/worksheets/sheet1.xml': data = f'<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{rows}</sheetData></worksheet>'.encode()
            if name == 'xl/styles.xml': data = local_styles.encode()
            new.writestr(name, data)
    profile = out / ('profile-' + lang) / 'user'
    profile.mkdir(parents=True, exist_ok=True)
    (profile / 'registrymodifications.xcu').write_text(f'''<?xml version="1.0" encoding="UTF-8"?><oor:items xmlns:oor="http://openoffice.org/2001/registry"><item oor:path="/org.openoffice.Setup/L10N"><prop oor:name="ooLocale" oor:op="fuse"><value>{locale}</value></prop></item></oor:items>''')
    result = out / lang
    result.mkdir(exist_ok=True)
    env = dict(os.environ, LANG=locale.replace('-', '_') + '.UTF-8', LC_ALL=locale.replace('-', '_') + '.UTF-8')
    subprocess.run(['soffice', '-env:UserInstallation=' + profile.parent.as_uri(), '--headless', '--convert-to', 'csv:Text - txt - csv (StarCalc):44,34,76,1,,0,false,true,true,false,false,-1', '--outdir', str(result), str(source)], check=True, env=env)
    with (result / 'display-Sheet.csv').open(encoding='utf-8-sig', newline='') as f: actual = [row[0] for row in csv.reader(f)]
    if not observe:
        expected = [case[lang] for case in cases]
        assert actual == expected, (lang, actual, expected)
    print(lang, actual)
