import vector from "./ifc-global-id-search.json";

/** 🧰 Creates an edition-specific IFC identity search fixture. */
export function globalIdFixture(edition: string): Buffer {
  const rows = vector.rows.map(row => "#" + row.id + "=" + row.type + "('" + row.guid + "',$,'" + row.name + "',$,$);").join("\n");
  return Buffer.from("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');\nFILE_NAME('search.ifc','2026-01-01T00:00:00',(''),(''),'','','');\nFILE_SCHEMA(('" + edition + "'));\nENDSEC;\nDATA;\n" + rows + "\n#2000=IFCPERSON('0BBBBBBBBBBBBBBBBBBBBB',$,$,$,$,$,$,$);\nENDSEC;\nEND-ISO-10303-21;\n");
}
