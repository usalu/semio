"""🕸️ Builds graph-fixture-stage: the graph storage reads the policy of its test fixture from the file it was moved to on 21 December. Usage: python3 -I graph-fixture-stage.py"""
import hashlib,json,os
R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/graph-fixture-stage/');K='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/💾️storage/';p=K+'🔧️custody/🟨️.mjs';assert not os.path.exists(S)
o=open(R+p,encoding='utf8').read();a='new URL("../🧬️schema/🕸️graph-fixture.json",';assert o.count(a)==1;t=o.replace(a,'new URL("../🧪️fixture/🧬️schema/🔣️.json",')
j=json.load(open(R+K+'🧪️fixture/🧬️schema/🔣️.json'));assert 'const' in j['definitions']['Policy'] and 'const' in j['definitions']['PublicationPolicy'];print('Policy',str(j['definitions']['Policy']['const'])[:300]);print('Publication',str(j['definitions']['PublicationPolicy']['const'])[:200])
h=hashlib.sha256(o.encode()).hexdigest();os.makedirs(S+'base');os.makedirs(os.path.dirname(S+'tree/'+p));open(S+'base/'+h,'w',encoding='utf8').write(o);open(S+'tree/'+p,'w',encoding='utf8').write(t)
json.dump({"version":1,"id":"graph-fixture-stage","lane":"agent","title":"The graph storage reads its fixture policy from the file it was moved to","after":[],"bases":{p:h},"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
