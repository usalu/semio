import io, json, pathlib, sys, zipfile
rows = json.loads(pathlib.Path(sys.argv[1]).read_text())
for case in rows:
    seen = {}
    names = []
    payload = io.BytesIO()
    with zipfile.ZipFile(payload, 'w') as archive:
        for page in case['pages']:
            seen[page] = seen.get(page, 0) + 1
            name = 'page-' + str(page + 1) + (('-' + str(seen[page])) if seen[page] > 1 else '') + '.png'
            names.append(name)
            archive.writestr(name, str(page))
    with zipfile.ZipFile(payload) as archive:
        assert archive.namelist() == case['names'] == names
        assert len(set(names)) == len(names)
        assert [int(archive.read(info)) for info in archive.infolist()] == case['pages']
print('independent ZIP vectors:', len(rows))
