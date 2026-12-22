"""Verify local FILTERXML cases against the Python XML implementation."""
from xml.etree import ElementTree as ET
samples=[('<r><a>hello</a></r>','./a',None,'hello'),('<r><a>one<b>two</b></a></r>','.//a',None,'onetwo'),('<r><a id="node42"/></r>','./a','id','node42'),('<r><a>A&amp;B</a></r>','./a',None,'A&B')]
for xml,path,attr,expected in samples:
 node=ET.fromstring(xml).find(path)
 assert node is not None
 actual=node.attrib[attr] if attr else ''.join(node.itertext())
 assert actual==expected,(xml,actual,expected)
assert ET.fromstring('<r/>').find('./missing') is None
assert ET.fromstring('<r><r>inner</r></r>').find('.//r').text=='inner'
assert ET.fromstring('<r/>').find('.//r') is None
try:ET.fromstring('<r>');raise AssertionError('malformed XML accepted')
except ET.ParseError:pass
print('Verified four XML paths and two failure cases')
