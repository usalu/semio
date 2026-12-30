import subprocess
import sys
import xml.etree.ElementTree as ET

root = ET.fromstring(subprocess.check_output([sys.argv[1]], text=True))
ns = {"s": "http://www.w3.org/2000/svg"}
assert len(root.findall("s:polyline", ns)) == 2
assert len(root.findall("s:circle", ns)) == 4
assert [element.text for element in root.findall("s:text", ns)] == ["A & <B>", "C", "One", "Two"]
assert root.findall("s:polyline", ns)[1].attrib["stroke-dasharray"] == "6 3"
print("SVG geometry and escaping passed")
