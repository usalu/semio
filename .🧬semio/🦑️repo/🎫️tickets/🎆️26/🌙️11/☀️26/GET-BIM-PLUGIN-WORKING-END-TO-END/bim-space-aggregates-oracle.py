import sys
import ifcopenshell

expected=[("Attic",["2.01"]),("Basement",["B.01","B.02"]),("Ground Floor",["0.01","0.02","0.03","0.04","0.05"]),("Upper Floor",["1.01","1.02","1.03","1.04"])]
for path in sys.argv[1:]:
 model=ifcopenshell.open(path)
 actual=[]
 for relation in model.by_type("IfcRelAggregates"):
  if relation.RelatingObject.is_a("IfcBuildingStorey") and relation.RelatedObjects and all(child.is_a("IfcSpace") for child in relation.RelatedObjects):
   actual.append((relation.RelatingObject.Name,[child.Name for child in relation.RelatedObjects]))
 assert actual==expected,(path,actual)
 altered=list(actual);altered[2]=(altered[2][0],list(reversed(altered[2][1])))
 assert altered!=expected
 print(path+": storey-space aggregation and source order match")
