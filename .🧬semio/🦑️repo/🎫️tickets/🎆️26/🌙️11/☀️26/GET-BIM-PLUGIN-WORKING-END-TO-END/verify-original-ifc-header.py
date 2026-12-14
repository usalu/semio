import ifcopenshell,json,sys,os
t=sys.argv[1]; caps=json.load(open(os.path.join(t,"ground-bay-history.vectors.json")))["captures"]
for c in caps:
 m=ifcopenshell.open(os.path.join(t,c["path"]))
 assert m.header.file_name.name=="Family House.ifc" and tuple(m.header.file_name.author)==("semio",) and tuple(m.header.file_name.organization)==("semio",)
 assert tuple(m.header.file_description.description)==("ViewDefinition []",) and m.header.file_description.implementation_level=="2;1"
 assert tuple(m.header.file_schema.schema_identifiers)==("IFC4",)
 print(c["path"],"header fields match")
