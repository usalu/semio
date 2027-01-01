/** 🚪️ Builds EnergyPlus import fixtures that retain their buildings while omitting one door. */
export type EnergyPlusOpening = {
  omittedName: string;
  missingConstruction: string;
  epjsonOpening: string;
  epjsonHost: string;
  idfHost: string;
  ring: number[][];
};

export function withOmittedEpjsonDoor(text: string, fixture: EnergyPlusOpening): string {
  const model = JSON.parse(text);
  const openings = model["FenestrationSurface:Detailed"];
  if (openings?.[fixture.epjsonOpening]?.building_surface_name !== fixture.epjsonHost) {
    throw Error("Missing authored epJSON opening fixture");
  }
  openings[fixture.omittedName] = {
    ...openings[fixture.epjsonOpening],
    surface_type: "Door",
    construction_name: fixture.missingConstruction,
  };
  return JSON.stringify(model);
}

export function withOmittedIdfDoor(text: string, fixture: EnergyPlusOpening): string {
  return `${text}\nFenestrationSurface:Detailed,${fixture.omittedName},Door,${fixture.missingConstruction},${fixture.idfHost},,0.5,,1,4,${fixture.ring.flat().join(",")};\n`;
}
