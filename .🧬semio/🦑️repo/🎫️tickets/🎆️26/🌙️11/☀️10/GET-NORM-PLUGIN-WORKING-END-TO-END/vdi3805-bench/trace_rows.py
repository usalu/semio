"""🧭️ Adds the rows of check B to the VDI 3805 trace: ids of checks the report already shows. Usage: trace_rows.py <subset any folder> <norm folder>."""
import importlib.util
import json
import re
import sys

A, NN = sys.argv[1:3]
sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("cg", NN + "/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py")
cg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(cg)
doc = json.load(open(A + "/🧭️spec-trace/🔣️.json", encoding="utf-8"))
B1, B2, B3, B4, B6, B20 = "VDI 3805 Blatt 1:2022-07", "VDI 3805 Blatt 2:2021-12", "VDI 3805 Blatt 3:2023-03", "VDI 3805 Blatt 4:2021-02", "VDI 3805 Blatt 6:2022-01", "VDI 3805 Blatt 20:2017-02"
ROWS = [
    ("fundamentals", "VD-01-HEADER", f"{B1} §4.1", "ManufacturerFile", ["vdi3805.1.charset", "vdi3805.1.headerVersion", "vdi3805.1.manufacturer"], "The file header states the character set, the header version and the manufacturer code.", "Der Dateikopf nennt Zeichensatz, Kopfversion und Herstellercode."),
    ("fundamentals", "VD-01-STRUCTURE", f"{B1} §4.1", "NativeRecord", ["vdi3805.1.structure", "vdi3805.1.records.family.", "vdi3805.1.records.field."], "Order, family field and field content of the native records.", "Reihenfolge, Familienfeld und Feldinhalt der nativen Datensätze."),
    ("fundamentals", "VD-01-IDENTITY", f"{B1} §4.1", "CatalogueProduct", ["vdi3805.1.identity.", "vdi3805.1.products.uniqueId"], "Product ids are unique and match the identity in record 100.", "Produkt-IDs sind eindeutig und entsprechen der Identität in Satz 100."),
    ("fundamentals", "VD-01-TITLE", f"{B1} §4.1", "NativeRecord", ["vdi3805.1.title.700."], "The title in record 700 matches the product title in each language.", "Der Titel in Satz 700 entspricht in jeder Sprache dem Produkttitel."),
    ("fundamentals", "VD-01-SYSTEM-NUMBER", f"{B1} §4.2", "BuildingSystemNumber", ["vdi3805.1.buildingSystemNumber"], "The building system number has a numeric system, subsystem and sequence.", "Die Gewerknummer hat ein numerisches Gewerk, Untergewerk und eine laufende Nummer."),
    ("fundamentals", "VD-01-ACCESSORIES", f"{B1} §4.5", "AccessoryLink", ["vdi3805.1.accessories."], "Accessories exist in the catalogue, have a quantity and are present where required.", "Zubehör ist im Katalog enthalten, hat eine Anzahl und ist vorhanden, wo es erforderlich ist."),
    ("fundamentals", "VD-01-COMPONENTS", f"{B1} §4.6", "CompositionLink", ["vdi3805.1.components."], "Components exist in the catalogue and have a quantity.", "Komponenten sind im Katalog enthalten und haben eine Anzahl."),
    ("fundamentals", "VD-01-GEOMETRY", f"{B1} §5.2", "ParametricGeometry", ["vdi3805.1.geometry.bbox.", "vdi3805.1.geometry.parameter.", "vdi3805.1.geometry.parameters."], "Bounding box and parameters of the product geometry.", "Begrenzungsrahmen und Parameter der Produktgeometrie."),
    ("fundamentals", "VD-01-CONNECTIONS", f"{B1} §5.2", "ConnectionPoint", ["vdi3805.1.geometry.connection."], "Id, medium, diameter, position and direction of the geometry connections.", "ID, Medium, Durchmesser, Position und Richtung der Geometrieanschlüsse."),
    ("sheet-rules", "VD-SHEET-MANDATORY", "VDI 3805 product sheet §4.1", "CatalogueProduct", ["vdi3805.*.mandatory.*"], "The native records hold the mandatory attributes of the product sheet.", "Die nativen Sätze enthalten die Pflichtattribute des Produktblatts."),
    ("sheet-rules", "VD-SHEET-DOMAIN", "VDI 3805 product sheet §4.1", "GenericAttribute", ["vdi3805.*.domain.*", "vdi3805.*.generic.value.*"], "Coded attributes and free attribute values are admitted.", "Codierte Attribute und freie Attributwerte sind zulässig."),
    ("sheet-rules", "VD-SHEET-RANGE", "VDI 3805 product sheet §4.2", "GenericAttribute", ["vdi3805.*.range.*"], "Numeric attributes lie within the bounds of the product sheet.", "Numerische Attribute liegen innerhalb der Grenzen des Produktblatts."),
    ("sheet-rules", "VD-SHEET-CURVE", "VDI 3805 product sheet §5.1", "CharacteristicCurve", ["vdi3805.*.curve.*"], "The points of a characteristic curve run in one direction.", "Die Punkte einer Kennlinie verlaufen in einer Richtung."),
    ("sheet-rules", "VD-SHEET-EDITION", "VDI 3805 product sheet, edition", "EditionProfileChoice", ["vdi3805.*.edition_profile", "vdi3805.*.editionBasis.*"], "The chosen edition governs the mandatory attributes. A missing choice is reported.", "Die gewählte Ausgabe bestimmt die Pflichtattribute. Eine fehlende Wahl wird gemeldet."),
    ("sheet-rules", "VD-SHEET-STATUS", "VDI 3805 product sheet, publication status", "SheetEntry", ["vdi3805.*.reserved", "vdi3805.*.reserved.*", "vdi3805.*.historical", "vdi3805.*.historical.*"], "A product on a reserved sheet number fails. A historical proposal is never reported as verified.", "Ein Produkt auf einer reservierten Blattnummer fällt durch. Ein historischer Vorschlag gilt nie als belegt."),
    ("sheet-rules", "VD-SHEET-RECORDS", "VDI 3805 product sheet §5", "NativeRecord", ["vdi3805.*.recordSchema.*"], "Reports for every product that the complete record definitions are not verified.", "Meldet für jedes Produkt, dass die vollständigen Datensatzdefinitionen nicht geprüft sind."),
    ("building-services", "VD-02-DN", f"{B2} §4.2.1", "CatalogueProduct", ["vdi3805.2.dn."], "The nominal diameter belongs to the DN series.", "Die Nennweite gehört zur DN-Reihe."),
    ("building-services", "VD-02-KVS", f"{B2} §4.2.2", "CatalogueProduct", ["vdi3805.2.kvs."], "The flow coefficient kvs reaches the minimum for its nominal diameter.", "Der Durchflusskoeffizient kvs erreicht den Mindestwert seiner Nennweite."),
    ("building-services", "VD-02-PN", f"{B2} §4.2.3", "CatalogueProduct", ["vdi3805.2.pn."], "The pressure class is stated and belongs to the code list.", "Die Druckstufe ist angegeben und gehört zur Codeliste."),
    ("building-services", "VD-02-AUTHORITY", f"{B2} §4.2.4", "CatalogueProduct", ["vdi3805.2.authority."], "Minimum and maximum valve authority form a valid range.", "Kleinste und größte Ventilautorität bilden einen gültigen Bereich."),
    ("building-services", "VD-02-CONNECTION", f"{B2} §4.2.5", "CatalogueProduct", ["vdi3805.2.connectionType."], "The connection type of the valve belongs to the code list.", "Die Anschlussart der Armatur gehört zur Codeliste."),
    ("building-services", "VD-02-CURVE", f"{B2} §5.1", "CharacteristicCurve", ["vdi3805.2.curve."], "Units, points and course of the valve curve, and its end point against kvs.", "Einheiten, Punkte und Verlauf der Ventilkennlinie sowie ihr Endpunkt gegenüber kvs."),
    ("building-services", "VD-03-OUTPUT", f"{B3} §4.1", "CatalogueProduct", ["vdi3805.3.qn."], "Nominal heat output of the heat generator.", "Nennwärmeleistung des Wärmeerzeugers."),
    ("building-services", "VD-03-FUEL", f"{B3} §4.2", "CatalogueProduct", ["vdi3805.3.fuel."], "The fuel or energy type belongs to the code list.", "Der Brennstoff oder Energieträger gehört zur Codeliste."),
    ("building-services", "VD-03-TEMPERATURES", f"{B3} §§4.3–4.4", "CatalogueProduct", ["vdi3805.3.flowTempMaxC.", "vdi3805.3.returnTempMinC."], "Maximum flow temperature and minimum return temperature.", "Maximale Vorlauftemperatur und minimale Rücklauftemperatur."),
    ("building-services", "VD-04-FLOW", f"{B4} §4.1", "CatalogueProduct", ["vdi3805.4.q."], "Nominal volume flow of the pump.", "Nennvolumenstrom der Pumpe."),
    ("building-services", "VD-04-EFFICIENCY", f"{B4} §4.2", "CatalogueProduct", ["vdi3805.4.eta."], "Hydraulic efficiency of the pump.", "Hydraulischer Wirkungsgrad der Pumpe."),
    ("building-services", "VD-04-RATINGS", f"{B4} §4.3", "CatalogueProduct", ["vdi3805.4.dnSuction.", "vdi3805.4.dnDischarge.", "vdi3805.4.nominalHeadM.", "vdi3805.4.motorPowerW."], "Suction and discharge diameter, nominal head and motor power.", "Saug- und druckseitige Nennweite, Nennförderhöhe und Motorleistung."),
    ("building-services", "VD-04-CURVE", f"{B4} §5.1", "CharacteristicCurve", ["vdi3805.4.qh.", "vdi3805.4.qhCurveRef."], "Reference, units, points and falling course of the Q-H curve.", "Verweis, Einheiten, Punkte und fallender Verlauf der Q-H-Kennlinie."),
    ("water-and-sanitary", "VD-04-CORRECTION-BASIS", f"{B4} §5.2.3, corrections of 2021 and 2022", "NativeRecord", ["vdi3805.4.correctionBasis."], "Reports that the correction file and the final sheet disagree on edition and start dates.", "Meldet, dass Berichtigungsdokument und endgültiges Blatt bei Ausgabe und Beginnterminen abweichen."),
    ("building-services", "VD-06-OUTPUT", f"{B6} §4.1", "CatalogueProduct", ["vdi3805.6.phi."], "Standard output at 75/65/20 °C.", "Normwärmeleistung bei 75/65/20 °C."),
    ("building-services", "VD-06-EXPONENT", f"{B6} §4.2", "CatalogueProduct", ["vdi3805.6.n."], "The heat exponent n lies in the admitted range.", "Der Heizexponent n liegt im zulässigen Bereich."),
    ("building-services", "VD-06-DIMENSIONS", f"{B6} §4.3", "CatalogueProduct", ["vdi3805.6.lengthM.", "vdi3805.6.heightM.", "vdi3805.6.depthM."], "Length, height and depth of the radiator.", "Länge, Höhe und Tiefe des Heizkörpers."),
    ("building-services", "VD-06-CONNECTION", f"{B6} §4.4", "CatalogueProduct", ["vdi3805.6.connectionType."], "The connection type of the radiator belongs to the code list.", "Die Anschlussart des Heizkörpers gehört zur Codeliste."),
    ("storage-records", "VD-20-IDENTITY-BASIS", f"{B20} §4.2.1, corrections 20-0017 to 20-0019", "NativeRecord", ["vdi3805.20.identityEncodingBasis."], "Reports the conflict between the stored identity and the published storage-type field.", "Meldet den Widerspruch zwischen gespeicherter Identität und veröffentlichtem Feld für die Speicherart."),
    ("storage-records", "VD-20-97001-BASIS", f"{B20} §4.2.5, correction 20-0013", "NativeRecord", ["vdi3805.20.connectionDesignationBasis."], "Reports the four added connection designations without interpreting a field.", "Meldet die vier zusätzlichen Anschlussbezeichnungen, ohne ein Feld auszulegen."),
]
held = set(doc["specIds"])
sections = {section["id"]: section for section in doc["sections"]}
if "sheet-rules" not in sections:
    sections["sheet-rules"] = {"id": "sheet-rules", "title": {"en": "Rules for every product sheet", "de": "Regeln für jedes Produktblatt"}, "specIds": []}
    doc["sections"].insert(1, sections["sheet-rules"])
for section, key, clause, entity, checks, en, de in ROWS:
    if key in held:
        continue
    doc["specIds"].append(key)
    sections[section]["specIds"].append(key)
    doc["items"].append({"id": key, "clause": clause, "entity": entity, "realisation": {"kind": "check", "checks": checks}, "description": {"en": en, "de": de}})
LIMIT = ("Compares the file with an import limit of this program; the standard sets none.", "Vergleicht die Datei mit einer Importgrenze dieses Programms; die Norm nennt keine.")
KEY = ("Compares a key with the id in the same document; no product value is judged.", "Vergleicht einen Schlüssel mit der ID im selben Dokument; kein Produktwert wird beurteilt.")
DATE = ("Tests whether the entered dates are valid and fit each other.", "Prüft, ob die eingegebenen Daten gültig sind und zueinander passen.")
INPUTS = [
    ("vdi3805.1.configuration.id.*", *KEY),
    ("vdi3805.1.curve.idKey.*", *KEY),
    ("vdi3805.1.geometry.idKey.*", *KEY),
    ("vdi3805.*.generic.key.*", "Tests whether a free attribute has a key at all.", "Prüft, ob ein freies Attribut überhaupt einen Schlüssel hat."),
    ("vdi3805.1.extensions.*-*", "Tests whether an extension field has a value.", "Prüft, ob ein Erweiterungsfeld einen Wert hat."),
    ("vdi3805.1.created", *DATE),
    ("vdi3805.1.correctionAsOf", *DATE),
    ("vdi3805.1.strictMode", "Reports the effect of a setting of this evaluation, not a rule for the product.", "Meldet die Wirkung einer Einstellung dieser Auswertung, keine Regel für das Produkt."),
    ("vdi3805.coverage.operative", "Lists the published sheets for which the catalogue holds no product.", "Nennt die veröffentlichten Blätter, für die der Katalog kein Produkt enthält."),
    ("vdi3805.*.sync.*", "Compares the entered attributes with the records of the same product.", "Vergleicht die eingegebenen Attribute mit den Datensätzen desselben Produkts."),
    *((f"vdi3805.1.limits.{leaf}", *LIMIT) for leaf in ("maxFileBytes", "maxRecords", "maxFieldLength", "maxNestingDepth")),
]
shape = json.load(open(cg.SCHEMA, encoding="utf-8"))["properties"]["inputChecks"]["items"]["properties"]["pattern"]["pattern"]
refused = [pattern for pattern, _, _ in INPUTS if not re.search(shape, pattern)]
doc["inputChecks"] = [{"pattern": pattern, "reason": {"en": en, "de": de}} for pattern, en, de in INPUTS if pattern not in refused]
doc["complete"] = not refused
print("refused by the shared schema", refused)
problems = cg.verify("vdi3805", doc)
problems += cg.accounting(doc, cg.coverage("vdi3805", doc, cg.files("vdi3805")))
print("problems", problems)
if not problems and "--write" in sys.argv:
    cg.write("vdi3805", doc)
found = cg.coverage("vdi3805", doc, cg.files("vdi3805"))
print(len(doc["items"]), {kind: len(ids) for kind, ids in found.items()})
print("\n".join(f"{kind} {template}" for kind in ("open", "input", "unnamed") for template in found[kind]))
