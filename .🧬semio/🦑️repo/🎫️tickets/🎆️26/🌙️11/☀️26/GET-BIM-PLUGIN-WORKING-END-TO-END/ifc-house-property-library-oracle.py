import hashlib
import pathlib
import sys
import json
import ifcopenshell

source, artifact = map(pathlib.Path, sys.argv[1:])
assert hashlib.sha256(source.read_bytes()).hexdigest() == "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b"
assert hashlib.sha256(artifact.read_bytes()).hexdigest() == "86eb1eb50f2bc316b46bbb7779b0a4770e77cd947856ef5d0950ad914d1b2025"
model = json.loads(source.read_text())
template = model["property_templates"]["pt-column"]
load_bearing, fire_rating = template["properties"]
assert (load_bearing["name"], load_bearing["kind"], load_bearing["required"], load_bearing["default_value"]["Boolean"]["value"]) == ("LoadBearing", "Boolean", False, False)
assert (fire_rating["name"], fire_rating["kind"], fire_rating["required"]) == ("FireRating", "Text", False)
file = ifcopenshell.open(str(artifact))
library, boolean, enumeration, enumerated, property_set = [file.by_id(i) for i in range(13, 18)]
assert library.is_a("IfcProjectLibrary") and library.GlobalId == "23ebOOho5Fg6cKC3bXlpBr"
assert boolean.is_a("IfcSimplePropertyTemplate")
assert (boolean.GlobalId, boolean.Name, boolean.Description, boolean.TemplateType, boolean.PrimaryMeasureType, boolean.Enumerators) == ("1BpTfhhF1ZxuZhHfDJB6nz", load_bearing["name"], "required=false;default=false;", "P_SINGLEVALUE", "IfcBoolean", None)
assert enumeration.is_a("IfcPropertyEnumeration") and enumeration.Name == fire_rating["name"] and enumeration.Unit is None
assert [v.is_a() for v in enumeration.EnumerationValues] == ["IfcLabel"] * len(fire_rating["allowed"])
assert [v.wrappedValue for v in enumeration.EnumerationValues] == [v["Text"]["value"] for v in fire_rating["allowed"]]
assert enumerated.is_a("IfcSimplePropertyTemplate")
assert (enumerated.GlobalId, enumerated.Name, enumerated.Description, enumerated.TemplateType, enumerated.PrimaryMeasureType, enumerated.Enumerators.id()) == ("25tpfvV4zl6ZoipGNc1bG9", fire_rating["name"], "required=false;", "P_ENUMERATEDVALUE", "IfcLabel", enumeration.id())
assert property_set.is_a("IfcPropertySetTemplate")
assert (property_set.GlobalId, property_set.Name, property_set.Description, property_set.TemplateType, property_set.ApplicableEntity) == ("2S$Ebu3i4WhW8vnlyG9rh2", "Pset_ColumnCommon", "pt-column", "PSET_TYPEDRIVENOVERRIDE", "IfcColumn,IfcColumnType")
assert tuple(row.id() for row in property_set.HasPropertyTemplates) == (boolean.id(), enumerated.id())
curtain = next(value for value in model["property_templates"]["pt-curtain"]["properties"] if value["name"] == "IsExternal")
assert (curtain["kind"], curtain["required"], curtain["default_value"]["Boolean"]["value"]) == ("Boolean", False, False)
curtain_property = file.by_id(18)
assert curtain_property.is_a("IfcSimplePropertyTemplate")
assert (curtain_property.GlobalId, curtain_property.Name, curtain_property.Description, curtain_property.TemplateType, curtain_property.PrimaryMeasureType) == ("3i9X4JPbG1C5HOWJ9vOWYN", curtain["name"], "required=false;default=false;", "P_SINGLEVALUE", "IfcBoolean")
thermal = next(value for value in model["property_templates"]["pt-curtain"]["properties"] if value["name"] == "ThermalTransmittance")
assert (thermal["kind"], thermal["required"], thermal["unit"], thermal["minimum"], thermal["maximum"]) == ("Real", False, "W/(m2.K)", 0, 5)
thermal_property = file.by_id(19)
assert thermal_property.is_a("IfcSimplePropertyTemplate")
assert (thermal_property.GlobalId, thermal_property.Name, thermal_property.TemplateType, thermal_property.PrimaryMeasureType) == ("1h6cMxGWSzWmtQaDNf7JQ7", thermal["name"], "P_SINGLEVALUE", "IfcReal")
assert thermal_property.Description == f"unit={thermal['unit']};required=false;minimum={thermal['minimum']};maximum={thermal['maximum']};"
curtain_set = file.by_id(20)
assert curtain_set.is_a("IfcPropertySetTemplate")
curtain_source = model["property_templates"]["pt-curtain"]
assert curtain_source["applies_to"] == ["CurtainWall"]
assert (curtain_set.GlobalId, curtain_set.Name, curtain_set.Description, curtain_set.TemplateType, curtain_set.ApplicableEntity) == ("2di7VrQJCp8ECWSDlIrLKc", curtain_source["name"], "pt-curtain", "PSET_OCCURRENCEDRIVEN", "IfcCurtainWall")
assert tuple(row.id() for row in curtain_set.HasPropertyTemplates) == (curtain_property.id(), thermal_property.id())
door_source = model["property_templates"]["pt-door"]
door_external = next(value for value in door_source["properties"] if value["name"] == "IsExternal")
assert (door_external["kind"], door_external["required"], door_external["default_value"]["Boolean"]["value"]) == ("Boolean", False, False)
door_property = file.by_id(21)
assert door_property.is_a("IfcSimplePropertyTemplate")
assert (door_property.GlobalId, door_property.Name, door_property.Description, door_property.TemplateType, door_property.PrimaryMeasureType) == ("3VgUPD9hXCwVDB6dqOjPId", door_external["name"], "required=false;default=false;", "P_SINGLEVALUE", "IfcBoolean")
security = next(value for value in door_source["properties"] if value["name"] == "SecurityRating")
assert (security["kind"], security["required"]) == ("Text", False)
door_enum = file.by_id(22)
assert door_enum.is_a("IfcPropertyEnumeration") and door_enum.Name == security["name"] and door_enum.Unit is None
assert [(value.is_a(), value.wrappedValue) for value in door_enum.EnumerationValues] == [("IfcLabel", value["Text"]["value"]) for value in security["allowed"]]
security_property = file.by_id(23)
assert security_property.is_a("IfcSimplePropertyTemplate")
assert (security_property.GlobalId, security_property.Name, security_property.Description, security_property.TemplateType, security_property.PrimaryMeasureType, security_property.Enumerators.id()) == ("3G1E1ahJQEW_UCZMhAwRky", security["name"], "required=false;", "P_ENUMERATEDVALUE", "IfcLabel", door_enum.id())
door_set = file.by_id(24)
assert door_set.is_a("IfcPropertySetTemplate")
assert door_source["applies_to"] == ["Door", "DoorType"]
assert (door_set.GlobalId, door_set.Name, door_set.Description, door_set.TemplateType, door_set.ApplicableEntity) == ("1mnAG3KrjaMFA1KI4M$s7r", door_source["name"], "pt-door", "PSET_TYPEDRIVENOVERRIDE", "IfcDoor,IfcDoorType")
assert tuple(row.id() for row in door_set.HasPropertyTemplates) == (door_property.id(), security_property.id())
energy_source = model["property_templates"]["pt-energy"]
heated, temperature = energy_source["properties"]
assert (heated["name"], heated["kind"], heated["required"], heated["default_value"]["Boolean"]["value"]) == ("HeatedZone", "Boolean", False, False)
heated_property = file.by_id(25)
assert heated_property.is_a("IfcSimplePropertyTemplate")
assert (heated_property.GlobalId, heated_property.Name, heated_property.Description, heated_property.TemplateType, heated_property.PrimaryMeasureType) == ("3ioHeYBN_YVFdrokLhR7xt", heated["name"], "required=false;default=false;", "P_SINGLEVALUE", "IfcBoolean")
assert (temperature["name"], temperature["kind"], temperature["required"], temperature["unit"], temperature["minimum"], temperature["maximum"]) == ("TargetTemperature", "Real", False, "°C", 5, 30)
temperature_property = file.by_id(26)
assert temperature_property.is_a("IfcSimplePropertyTemplate")
assert (temperature_property.GlobalId, temperature_property.Name, temperature_property.TemplateType, temperature_property.PrimaryMeasureType) == ("2cia_tXDHatjd2VlPPJA0d", temperature["name"], "P_SINGLEVALUE", "IfcReal")
assert temperature_property.Description == f"unit={temperature['unit']};required=false;minimum={temperature['minimum']};maximum={temperature['maximum']};"
energy_set = file.by_id(27)
assert energy_set.is_a("IfcPropertySetTemplate")
assert energy_source["applies_to"] == ["Space"]
assert (energy_set.GlobalId, energy_set.Name, energy_set.Description, energy_set.TemplateType, energy_set.ApplicableEntity) == ("1gK2XZprIxEmQWyhqiAVj8", energy_source["name"], "pt-energy", "PSET_OCCURRENCEDRIVEN", "IfcSpace")
assert tuple(row.id() for row in energy_set.HasPropertyTemplates) == (heated_property.id(), temperature_property.id())
roof_source = model["property_templates"]["pt-roof"]
roof_real, roof_fire = roof_source["properties"]
roof_property, roof_enum, roof_fire_property, roof_set = [file.by_id(index) for index in range(28, 32)]
assert roof_property.is_a("IfcSimplePropertyTemplate")
assert (roof_property.GlobalId, roof_property.Name, roof_property.TemplateType, roof_property.PrimaryMeasureType) == ("0PemvcUwPx4lciCl30wjhr", roof_real["name"], "P_SINGLEVALUE", "IfcReal")
assert roof_property.Description == f"unit={roof_real['unit']};required=false;minimum={roof_real['minimum']};maximum={roof_real['maximum']};"
assert roof_enum.is_a("IfcPropertyEnumeration") and roof_enum.Name == roof_fire["name"] and roof_enum.Unit is None
assert [(value.is_a(), value.wrappedValue) for value in roof_enum.EnumerationValues] == [("IfcLabel", value["Text"]["value"]) for value in roof_fire["allowed"]]
assert roof_fire_property.is_a("IfcSimplePropertyTemplate")
assert (roof_fire_property.GlobalId, roof_fire_property.Name, roof_fire_property.Description, roof_fire_property.TemplateType, roof_fire_property.PrimaryMeasureType, roof_fire_property.Enumerators.id()) == ("3pY1bg$PSnN6xmpdtSBsdK", roof_fire["name"], "required=false;", "P_ENUMERATEDVALUE", "IfcLabel", roof_enum.id())
assert roof_set.is_a("IfcPropertySetTemplate") and roof_source["applies_to"] == ["Roof", "RoofType"]
assert (roof_set.GlobalId, roof_set.Name, roof_set.Description, roof_set.TemplateType, roof_set.ApplicableEntity) == ("0afh0Y5qgHJE9bROC9h3OS", roof_source["name"], "pt-roof", "PSET_TYPEDRIVENOVERRIDE", "IfcRoof,IfcRoofType")
assert tuple(row.id() for row in roof_set.HasPropertyTemplates) == (roof_property.id(), roof_fire_property.id())

space_source = model["property_templates"]["pt-space"]
space_properties = {value["name"]: value for value in space_source["properties"]}
for index, name, guid in (
    (32, "OccupancyType", "02_5g_anZTs1bEGt787Gqg"),
    (33, "Reference", "0IjZoW3V_zIBFIwg1WXaRr"),
):
    prop = space_properties[name]
    row = file.by_id(index)
    assert (prop["kind"], prop["required"]) == ("Text", False)
    assert row.is_a("IfcSimplePropertyTemplate")
    assert (row.GlobalId, row.Name, row.Description, row.TemplateType, row.PrimaryMeasureType, row.Enumerators) == (
        guid, name, "required=false;", "P_SINGLEVALUE", "IfcLabel", None
    )
space_set = file.by_id(34)
assert space_source["applies_to"] == ["Space"] and space_set.is_a("IfcPropertySetTemplate")
assert (space_set.GlobalId, space_set.Name, space_set.Description, space_set.TemplateType, space_set.ApplicableEntity) == (
    "32omahxYd6WoAMRe26Vvq2", space_source["name"], "pt-space", "PSET_OCCURRENCEDRIVEN", "IfcSpace"
)
assert tuple(row.id() for row in space_set.HasPropertyTemplates) == (32, 33)

wall_source = model["property_templates"]["pt-wall"]
wall_properties = {value["name"]: value for value in wall_source["properties"]}
for index, name, guid in (
    (35, "IsExternal", "3ISiuM804sy8CmD3bMWFcB"),
    (36, "LoadBearing", "1FKKdHGhAPtlvKjoVldI_F"),
):
    prop = wall_properties[name]
    row = file.by_id(index)
    assert (prop["kind"], prop["required"], prop["default_value"]["Boolean"]["value"]) == ("Boolean", False, False)
    assert row.is_a("IfcSimplePropertyTemplate")
    assert (row.GlobalId, row.Name, row.Description, row.TemplateType, row.PrimaryMeasureType, row.Enumerators) == (
        guid, name, "required=false;default=false;", "P_SINGLEVALUE", "IfcBoolean", None
    )
wall_fire = wall_properties["FireRating"]
wall_enum, wall_fire_row, wall_thermal_row, wall_set = [file.by_id(index) for index in range(37, 41)]
assert wall_enum.is_a("IfcPropertyEnumeration") and wall_enum.Name == wall_fire["name"] and wall_enum.Unit is None
assert [(value.is_a(), value.wrappedValue) for value in wall_enum.EnumerationValues] == [
    ("IfcLabel", value["Text"]["value"]) for value in wall_fire["allowed"]
]
assert wall_fire_row.is_a("IfcSimplePropertyTemplate")
assert (wall_fire_row.GlobalId, wall_fire_row.Name, wall_fire_row.Description, wall_fire_row.TemplateType, wall_fire_row.PrimaryMeasureType, wall_fire_row.Enumerators.id()) == (
    "3Lx$E8kDmKnriWQJqdjye9", wall_fire["name"], "required=false;", "P_ENUMERATEDVALUE", "IfcLabel", wall_enum.id()
)
wall_thermal = wall_properties["ThermalTransmittance"]
assert (wall_thermal["kind"], wall_thermal["required"], wall_thermal["unit"], wall_thermal["minimum"], wall_thermal["maximum"]) == (
    "Real", False, "W/(m2.K)", 0, 5
)
assert wall_thermal_row.is_a("IfcSimplePropertyTemplate")
assert (wall_thermal_row.GlobalId, wall_thermal_row.Name, wall_thermal_row.TemplateType, wall_thermal_row.PrimaryMeasureType) == (
    "34VPOSA3LpxsqAWT$nCs$V", wall_thermal["name"], "P_SINGLEVALUE", "IfcReal"
)
assert wall_thermal_row.Description == f"unit={wall_thermal['unit']};required=false;minimum={wall_thermal['minimum']};maximum={wall_thermal['maximum']};"
assert wall_source["applies_to"] == ["Wall", "WallType"] and wall_set.is_a("IfcPropertySetTemplate")
assert (wall_set.GlobalId, wall_set.Name, wall_set.Description, wall_set.TemplateType, wall_set.ApplicableEntity) == (
    "2sVoPIDvRxJdw65AuCfdgz", wall_source["name"], "pt-wall", "PSET_TYPEDRIVENOVERRIDE", "IfcWall,IfcWallType"
)
assert tuple(row.id() for row in wall_set.HasPropertyTemplates) == (35, 36, 38, 39)

window_source = model["property_templates"]["pt-window"]
window_properties = {value["name"]: value for value in window_source["properties"]}
for index, name, guid, unit, maximum in (
    (41, "ThermalTransmittance", "3TE_ruggLNksuyTggCQFTJ", "W/(m2.K)", 5),
    (42, "GlazingAreaFraction", "16Grv23e0D3MPa5o1Nw$_l", None, 1),
):
    prop = window_properties[name]
    row = file.by_id(index)
    assert (prop["kind"], prop["required"], prop.get("unit"), prop["minimum"], prop["maximum"]) == (
        "Real", False, unit, 0, maximum
    )
    assert row.is_a("IfcSimplePropertyTemplate")
    assert (row.GlobalId, row.Name, row.TemplateType, row.PrimaryMeasureType, row.Enumerators) == (
        guid, name, "P_SINGLEVALUE", "IfcReal", None
    )
    unit_prefix = f"unit={unit};" if unit is not None else ""
    assert row.Description == f"{unit_prefix}required=false;minimum=0;maximum={maximum};"
window_set = file.by_id(43)
assert window_source["applies_to"] == ["Window", "WindowType"] and window_set.is_a("IfcPropertySetTemplate")
assert (window_set.GlobalId, window_set.Name, window_set.Description, window_set.TemplateType, window_set.ApplicableEntity) == (
    "3TEpQ_5NVWNKHGd1K9824M", window_source["name"], "pt-window", "PSET_TYPEDRIVENOVERRIDE", "IfcWindow,IfcWindowType"
)
assert tuple(row.id() for row in window_set.HasPropertyTemplates) == (41, 42)
declaration = file.by_id(44)
assert declaration.is_a("IfcRelDeclares") and declaration.GlobalId == "3LTVFtuuYOSxkj351DeVNC"
assert declaration.RelatingContext == library
sets = tuple(declaration.RelatedDefinitions)
assert all(row.is_a("IfcPropertySetTemplate") for row in sets)
assert tuple(row.id() for row in sets) == (17, 20, 24, 27, 31, 34, 40, 43)
assert {row.Description for row in sets} == set(model["property_templates"])
print("Historical IFC4 House: IfcOpenShell verified rows 13 through 44, including eight actual property sets and their library declaration.")
