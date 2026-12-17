import pathlib, xml.etree.ElementTree as ET
cases=pathlib.Path(__file__).with_name("xml-error-ownership-cases.txt")
for row in cases.read_text(encoding="utf-8").splitlines():
    name,source,_=row.split("|",2)
    try: ET.fromstring(source)
    except ET.ParseError: print(name+": rejected")
    else: raise AssertionError(name+" was accepted")
