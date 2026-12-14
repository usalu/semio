import hashlib
import sys
import ifcopenshell

EXPECTED_MEMBERS = [3606,3612,3620,3630,3640,3650,3658,3666,3674,3682,3816,3824,3832,3840,3848,3856,3864,3933,3941,3947,3953,3959,3965,3973,3981,3987,3995,4001,4070,4078,4084,4090,4096,4102,4108,4114]
EXPECTED_AGGREGATES = [(466,[475]),(475,[479]),(479,[483,487,489,493]),(483,[2328]),(487,[2335,3243]),(489,[3251,3263,3276,3289,3302]),(493,[3314,3326,3338,3350]),(1959,[1965,1971,1977]),(1979,[1985,1991,1997,2003,2009]),(2056,[2062,2068]),(2070,[2076,2082,2088]),(2094,[2100]),(2106,[2112]),(2126,[2132,2138,2144,2150,2156])]

def check(path):
    graph = ifcopenshell.open(path)
    assert graph.schema == "IFC4", (path, graph.schema)
    group = graph.by_id(4115)
    assert group.is_a("IfcRelAssignsToGroup")
    assert group.RelatingGroup.id() == 3600 and group.RelatingGroup.is_a("IfcStructuralAnalysisModel")
    members = [x.id() for x in group.RelatedObjects]
    assert members == EXPECTED_MEMBERS, (path, members)
    assert all(x.is_a("IfcStructuralMember") for x in group.RelatedObjects)
    declaration = graph.by_id(4116)
    assert declaration.is_a("IfcRelDeclares")
    assert declaration.RelatingContext.id() == 466 and declaration.RelatingContext.is_a("IfcProject")
    assert [x.id() for x in declaration.RelatedDefinitions] == [13]
    assert declaration.RelatedDefinitions[0].is_a("IfcProjectLibrary")
    for number, (parent, children) in enumerate(EXPECTED_AGGREGATES, 4117):
        row = graph.by_id(number)
        assert row.is_a("IfcRelAggregates"), (path, number, row.is_a())
        assert row.RelatingObject.id() == parent and [x.id() for x in row.RelatedObjects] == children, (path, number)
    assert members != list(reversed(EXPECTED_MEMBERS))
    with open(path, "rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    print(f"PASS {path} sha256={digest} members={len(members)} declaration=466->13 aggregates={len(EXPECTED_AGGREGATES)}")

if __name__ == "__main__":
    assert len(sys.argv) >= 2, "usage: python verify-house-structural-relationships.py capture.ifc ..."
    for path in sys.argv[1:]:
        check(path)
