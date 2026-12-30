/// <reference path="./🗄️.d.ts" />
import sql from "./🗄️.sql" with {type:"text"};
import type {Din18599Snapshot,ThermalZone,EnvelopeElement,HeatingSystem,DhwSystem,VentilationSystem,CoolingPlant,LightingSystem,Renewables} from "../../../🧬️schema/📸️snapshot/🟦️.ts";
import {ArtifactSqliteProjection,artifactSqliteTables,artifactSqliteCheckpoint,artifactSqliteInteger,artifactSqliteText,artifactSqliteOrderedRowsControlled,type ArtifactSqliteOptions} from "@semio-tech/framework/io/sqlite-snapshot/artifact";
import {encodeIeee754Cells,ieee754IsNull,readBinary64,type Ieee754Column,type Ieee754Cell} from "@semio-tech/framework/io/sqlite-snapshot/ieee754";
import {type Binary64} from "@semio-tech/framework/value/ieee754";
import type {SqliteDatabase,SqliteRow} from "@semio-tech/framework/io/sqlite-snapshot";

type ExactFields<T,K extends keyof T>=Omit<T,K>&{[P in K]:Binary64};
export type Din18599SqliteZone=Omit<ExactFields<ThermalZone,"areaM2"|"volumeM3"|"thetaIHeatC"|"thetaICoolC"|"internalGainsWM2"|"lightingPowerWM2"|"cWirkWhM2k">,"facadeDaylight"|"lightingRoomIndex">&{facadeDaylight:{roomDepthM:Binary64;roomWidthM:Binary64;openingWidthM:Binary64;lintelHeightM:Binary64;workPlaneHeightM:Binary64;allowExtendedDepth:boolean;reference:string}|null;lightingRoomIndex:{roomLengthM:Binary64;roomWidthM:Binary64;luminaireHeightM:Binary64;workPlaneHeightM:Binary64;reference:string}|null};
export type Din18599SqliteElement=Omit<ExactFields<EnvelopeElement,"areaM2"|"uValueWM2k"|"orientationDeg"|"tiltDeg"|"gValue"|"fc">,"kind"|"adjacency"|"transparentAreaRatio">&{transparentAreaRatio:Binary64|null;kind:"Wall"|"Roof"|"Floor"|"Door"|"Window"|"CurtainWall"|"RoofGlazing"|"RoofDome"|"GlazedDoor"|"GroundSlabPerimeter"|"GroundSlabInterior"|"RoofWindow"|"RooflightStrip";adjacency:"Outdoor"|"Ground"|"Unheated"|"Heated"|"UnheatedAttic"};
export type Din18599SqliteHeating=ExactFields<HeatingSystem,"generationEfficiency"|"distributionEfficiency"|"storageEfficiency"|"transferEfficiency">;
export type Din18599SqliteDhw=ExactFields<DhwSystem,"specificDemandKwhPersonA"|"storageLossKwhA"|"distributionLossKwhA">;
export type Din18599SqliteVentilation=ExactFields<VentilationSystem,"airflowM3H"|"heatRecoveryEta"|"fanPowerW">;
export type Din18599SqliteCoolingPlant=ExactFields<CoolingPlant,"eer">;
export type Din18599SqliteLighting=ExactFields<LightingSystem,"controlFactor">;
type SqlitePvMonthlyEvidence = {
  meanPeakPowerKw: Binary64;
  performanceFactor: Binary64;
  planeIrradiationKwhM2: Binary64[];
  operatingMode: "siteUse" | "fullGridExport";
};
export type Din18599SqliteWind = {nearBuilding:boolean;hubHeightM:Binary64;heightExponent:Binary64;ratedPowerKw:Binary64;windSpeedAt10mMps:Binary64[];windSource:string;powerSource:string;powerClasses:{upperMps:Binary64|null;netPowerKw:Binary64}[]};
export type Din18599SqliteRenewables = Omit<ExactFields<Renewables,"pvAreaM2"|"pvEfficiency"|"solarThermalKwhA">,"pvMonthly"|"windProduction"|"heatLedCogeneration"> & {
  pvMonthly: SqlitePvMonthlyEvidence | null;
  windProduction: Din18599SqliteWind | null;
  heatLedCogeneration: {heatLed:boolean;annualDeliveredHeatKwh:Binary64;networkEfficiency:Binary64;cogenerationHeatShare:Binary64;electricityToHeatRatio:Binary64;cogenerationTotalEfficiency:Binary64;peakHeatEfficiency:Binary64;reference:string}|null;
};
/** ⚡️ Complete building energy subject with thirty-one exact numeric domains, twelve exact climate months and the derived climate-table identity. */
export type Din18599SqliteSnapshot=Omit<ExactFields<Din18599Snapshot,"netFloorAreaM2"|"heatedVolumeM3"|"gegQpFactor"|"deltaUWbWM2k">,"buildingCategory"|"attachment"|"useClass"|"method"|"automationClass"|"constructionState"|"zones"|"elements"|"heating"|"dhw"|"ventilation"|"cooling"|"lighting"|"renewables"|"climate"|"thermalBridgeCorrection"|"airTreatmentEvidence">&{airTreatmentEvidence?:{period:string;process:string;indicatorKwhPerM3H:Binary64;airflowM3H:Binary64;indicatorReference:string;airflowReference:string;scope:string}|null;thermalBridgeCorrection:{category:"A"|"B";coverageConfirmed:boolean;bridges:{id:string;source:string;lengthM:Binary64;actualPsiWMk:Binary64;referencePsiWMk:Binary64|null}[]}|null;buildingCategory:"Residential"|"NonResidential";attachment:"Detached"|"SemiDetached"|"EndTerrace"|"MidTerrace";useClass:Din18599Snapshot["useClass"];method:"DetailedMonthly"|"Tabular";automationClass:"A"|"B"|"C"|"D";constructionState:"NewBuilding"|"ExistingBuilding";zones:Din18599SqliteZone[];elements:Din18599SqliteElement[];heating:Din18599SqliteHeating;dhw:Din18599SqliteDhw;ventilation:Din18599SqliteVentilation;cooling:{plant:Din18599SqliteCoolingPlant|null};lighting:Din18599SqliteLighting;renewables:Din18599SqliteRenewables;climate:{thetaEC:Binary64[];gHWM2:Binary64[]}};
export const DIN18599_SQLITE_SCHEMA:string=sql;
const DOCUMENT_FLOATS:readonly Ieee754Column[]=[5,6,7,8].map(index=>({index,width:64}));
const ZONE_FLOATS:readonly Ieee754Column[]=[7,8,9,10,12,13,15].map(index=>({index,width:64}));
const ELEMENT_FLOATS:readonly Ieee754Column[]=[8,9,10,11,12,13,14].map(index=>({index,width:64}));
const HEATING_FLOATS:readonly Ieee754Column[]=[2,3,4,5].map(index=>({index,width:64}));
const DHW_FLOATS:readonly Ieee754Column[]=[2,3,4].map(index=>({index,width:64}));
const VENTILATION_FLOATS:readonly Ieee754Column[]=DHW_FLOATS;
const PLANT_FLOATS:readonly Ieee754Column[]=[{index:2,width:64}];
const LIGHTING_FLOATS:readonly Ieee754Column[]=PLANT_FLOATS;
const RENEWABLES_FLOATS:readonly Ieee754Column[]=DHW_FLOATS;
const CLIMATE_FLOATS:readonly Ieee754Column[]=[2,3].map(index=>({index,width:64}));
const PV_MONTHLY_FLOATS = CLIMATE_FLOATS;
const PV_MONTH_FLOATS = PLANT_FLOATS;
const WIND_FLOATS:readonly Ieee754Column[]=[3,4,5].map(index=>({index,width:64}));
const WIND_CLASS_FLOATS:readonly Ieee754Column[]=[3,4].map(index=>({index,width:64}));
const COGENERATION_FLOATS:readonly Ieee754Column[]=[3,4,5,6,7,8].map(index=>({index,width:64}));
const FACADE_FLOATS:readonly Ieee754Column[]=[2,3,4,5,6].map(index=>({index,width:64}));
const ROOM_INDEX_FLOATS:readonly Ieee754Column[]=[2,3,4,5].map(index=>({index,width:64}));
const AIR_TREATMENT_FLOATS:readonly Ieee754Column[]=[4,5].map(index=>({index,width:64}));
const BRIDGE_FLOATS:readonly Ieee754Column[]=[5,6,7].map(index=>({index,width:64}));
type Entities=Map<bigint,SqliteRow>;
function choice<T extends string>(value:string,values:readonly T[]):T{const owned=values.find(v=>v===value);if(owned===undefined)throw Error("DIN18599 unsupported owned choice");return owned}
function unsigned(value:number):bigint{if(!Number.isInteger(value)||value<0||value>4294967295)throw Error("DIN18599 integer exceeds unsigned32 width");return BigInt(value)}
function readUnsigned(row:SqliteRow,column:number):number{const v=artifactSqliteInteger(row,column);if(v<0n||v>4294967295n)throw Error("DIN18599 integer exceeds unsigned32 width");return Number(v)}
async function checkpoint(options:ArtifactSqliteOptions,position:number,total:number):Promise<void>{if(position%256===0)await artifactSqliteCheckpoint(options,"reconstructSnapshot",position,total,position>0)}
async function entities(rows:readonly SqliteRow[],columns:number,floats:readonly Ieee754Column[],options:ArtifactSqliteOptions):Promise<Entities>{const result:Entities=new Map();for(let position=0;position<rows.length;position++){await checkpoint(options,position,rows.length);const row=rows[position]!;if(row.values.length!==columns+floats.length*2||row.rowid<=0n||artifactSqliteInteger(row,0)!==row.rowid||result.has(row.rowid))throw Error("DIN18599 requires exact fields and unique positive aliased identities");for(const column of floats)if(!ieee754IsNull(row,column.index,floats))readBinary64(row,column.index,floats);result.set(row.rowid,row)}return result}
async function one(rows:readonly SqliteRow[],columns:number,floats:readonly Ieee754Column[],options:ArtifactSqliteOptions,document=true):Promise<SqliteRow>{const result=await entities(rows,columns,floats,options);if(result.size!==1||!result.has(1n))throw Error("DIN18599 mandatory singleton identity must be one");const row=result.get(1n)!;if(document&&artifactSqliteInteger(row,1)!==1n)throw Error("DIN18599 singleton has a foreign parent");return row}
async function ordered(rows:Iterable<SqliteRow>,options:ArtifactSqliteOptions):Promise<SqliteRow[]>{const result:SqliteRow[]=[];for(const row of rows){await checkpoint(options,result.length,0);if(artifactSqliteInteger(row,1)!==1n)throw Error("DIN18599 entity has a foreign document");result.push(row)}return artifactSqliteOrderedRowsControlled(result,2,options)}
async function write(out:ArtifactSqliteProjection,table:string,cells:readonly Ieee754Cell[],floats:readonly Ieee754Column[],options:ArtifactSqliteOptions,identity?:bigint):Promise<bigint>{return out.insert(table,encodeIeee754Cells([0n,...cells],floats,options.maxColumns).slice(1),identity)}

/** 📤️ Projects complete building geometry, all plant systems, the twelve climate months and the climate-table identity into twelve domain tables. */
export async function din18599SnapshotToSqliteDatabase(s:Din18599SqliteSnapshot,options:ArtifactSqliteOptions={}):Promise<SqliteDatabase>{
 const out=await ArtifactSqliteProjection.create(sql,options);await write(out,"din18599_document",[choice(s.buildingCategory,["Residential","NonResidential"]as const),choice(s.attachment,["Detached","SemiDetached","EndTerrace","MidTerrace"]as const),choice(s.useClass,["Residential","Office","School","ResidentialUpToTwoDwellings","ResidentialMultifamily"]as const),choice(s.method,["DetailedMonthly","Tabular"]as const),s.netFloorAreaM2,s.heatedVolumeM3,s.gegQpFactor,s.deltaUWbWM2k,choice(s.automationClass,["A","B","C","D"]as const),choice(s.constructionState,["NewBuilding","ExistingBuilding"]as const)],DOCUMENT_FLOATS,options,1n);
 if(s.climate.thetaEC.length!==12||s.climate.gHWM2.length!==12)throw Error("DIN18599 climate requires exactly the twelve calendar months");for(let month=0;month<12;month++)await write(out,"din18599_climate_month",[1n,s.climate.thetaEC[month]!,s.climate.gHWM2[month]!],CLIMATE_FLOATS,options,BigInt(month+1));
 const c=s.climateTable;await write(out,"din18599_climate_child",[1n,c.childId,c.target.artifactId,c.target.dialect.artifactKind,c.target.dialect.standard,c.target.dialect.subset],[],options,1n);
 for(let position=0;position<s.zones.length;position++){const z=s.zones[position]!;await write(out,"din18599_zone",[1n,BigInt(position),z.id,z.labelEn,z.labelDe,choice(z.usageProfile,["WFH","Office","School"]as const),z.areaM2,z.volumeM3,z.thetaIHeatC,z.thetaICoolC,unsigned(z.occupants),z.internalGainsWM2,z.lightingPowerWM2,choice(z.thermalMassClass,["Light","Medium","Heavy","Custom"]as const),z.cWirkWhM2k,z.fanSchedule===null?null:choice(z.fanSchedule,["individualOffice2018","groupOffice2018","classroomOrKindergarten2018"] as const),z.occupancyProfile===null?null:choice(z.occupancyProfile,["individualOffice2018","groupOffice2018","openPlanOffice2018","meetingAndSeminar2018","serviceCounterHall2018","retail2018","refrigeratedFoodRetail2018","schoolClassroom2018","lectureHallAuditorium2018","patientBedroom2018","hotelRoom2018","canteen2018","restaurant2018","commercialKitchen2018","kitchenSupport2018","washrooms2018","otherOccupiedRoom2018","ancillaryRoom2018","circulation2018","storageTechnicalArchive2018","dataCentre2018","industrialHeavyWork2018","industrialMediumWork2018","industrialLightWork2018","spectatorArea2018","theatreFoyer2018","theatreStage2018","exhibitionAndCongress2018","museumConservation2018","libraryReading2018","libraryOpenAccess2018","libraryStorage2018","sportsHall2018","privateCarPark2018","publicCarPark2018","sauna2018","fitness2018","laboratory2018","diagnosisTreatment2018","specialistCare2018","generalCareCirculation2018","healthcarePractice2018","logisticsHall2018"] as const)],ZONE_FLOATS,options)}
 for(let position=0;position<s.zones.length;position++){
  const z=s.zones[position]!, id=BigInt(position+1), facade=z.facadeDaylight, room=z.lightingRoomIndex;
  if(facade!==null)await write(out,"din18599_facade_daylight",[id,facade.roomDepthM,facade.roomWidthM,facade.openingWidthM,facade.lintelHeightM,facade.workPlaneHeightM,facade.allowExtendedDepth?1n:0n,facade.reference],FACADE_FLOATS,options,id);
  if(room!==null)await write(out,"din18599_lighting_room_index",[id,room.roomLengthM,room.roomWidthM,room.luminaireHeightM,room.workPlaneHeightM,room.reference],ROOM_INDEX_FLOATS,options,id);
 }
 for(let position=0;position<s.elements.length;position++){const e=s.elements[position]!;await write(out,"din18599_element",[1n,BigInt(position),e.id,e.labelEn,e.labelDe,choice(e.kind,["Wall","Roof","Floor","Door","Window","CurtainWall","RoofGlazing","RoofDome","GlazedDoor","GroundSlabPerimeter","GroundSlabInterior","RoofWindow","RooflightStrip"]as const),e.zoneId,e.areaM2,e.uValueWM2k,e.orientationDeg,e.tiltDeg,e.gValue,e.fc,e.transparentAreaRatio,choice(e.adjacency,["Outdoor","Ground","Unheated","Heated","UnheatedAttic"]as const)],ELEMENT_FLOATS,options)}
 const h=s.heating;await write(out,"din18599_heating",[1n,h.generationEfficiency,h.distributionEfficiency,h.storageEfficiency,h.transferEfficiency,h.energyCarrier],HEATING_FLOATS,options,1n);const d=s.dhw;await write(out,"din18599_dhw",[1n,d.specificDemandKwhPersonA,d.storageLossKwhA,d.distributionLossKwhA,d.energyCarrier,unsigned(d.dwellingCount)],DHW_FLOATS,options,1n);const v=s.ventilation;await write(out,"din18599_ventilation",[1n,v.airflowM3H,v.heatRecoveryEta,v.fanPowerW],VENTILATION_FLOATS,options,1n);
 await write(out,"din18599_cooling",[1n],[],options,1n);if(s.cooling.plant!==null){const p=s.cooling.plant;await write(out,"din18599_cooling_plant",[1n,p.eer,p.energyCarrier],PLANT_FLOATS,options,1n)}await write(out,"din18599_lighting",[1n,s.lighting.controlFactor],LIGHTING_FLOATS,options,1n);const r=s.renewables;await write(out,"din18599_renewables",[1n,r.pvAreaM2,r.pvEfficiency,r.solarThermalKwhA],RENEWABLES_FLOATS,options,1n);
  if (r.heatLedCogeneration !== null) { const e=r.heatLedCogeneration; await write(out,"din18599_cogeneration",[1n,e.heatLed?1n:0n,e.annualDeliveredHeatKwh,e.networkEfficiency,e.cogenerationHeatShare,e.electricityToHeatRatio,e.cogenerationTotalEfficiency,e.peakHeatEfficiency,e.reference],COGENERATION_FLOATS,options,1n); }
  if (r.windProduction !== null) {
    const wind = r.windProduction;
    if (wind.windSpeedAt10mMps.length !== 12) throw Error("DIN18599 wind evidence requires twelve calendar months");
    await write(out,"din18599_wind_production",[1n,wind.nearBuilding?1n:0n,wind.hubHeightM,wind.heightExponent,wind.ratedPowerKw,wind.windSource,wind.powerSource],WIND_FLOATS,options,1n);
    for (const [month,speed] of wind.windSpeedAt10mMps.entries()) await write(out,"din18599_wind_month",[1n,speed],PV_MONTH_FLOATS,options,BigInt(month+1));
    for (const [position,item] of wind.powerClasses.entries()) await write(out,"din18599_wind_class",[1n,BigInt(position),item.upperMps,item.netPowerKw],WIND_CLASS_FLOATS,options);
  }
  const pv = r.pvMonthly;
  if (pv !== null) {
    if (pv.planeIrradiationKwhM2.length !== 12) throw Error("DIN18599 PV evidence requires twelve calendar months");
    await write(out, "din18599_pv_monthly", [1n, pv.meanPeakPowerKw, pv.performanceFactor, choice(pv.operatingMode,["siteUse","fullGridExport"] as const)], PV_MONTHLY_FLOATS, options, 1n);
    for (const [month, irradiation] of pv.planeIrradiationKwhM2.entries()) {
      await write(out, "din18599_pv_month", [1n, irradiation], PV_MONTH_FLOATS, options, BigInt(month + 1));
    }
  }
  for (const [position, statement] of (s.statedZeros ?? []).entries()) await write(out,"din18599_stated_zero",[1n,BigInt(position),statement.path,statement.reason],[],options);
  const air = s.airTreatmentEvidence;
  if (air) await write(out,"din18599_air_treatment",[1n,air.period,air.process,air.indicatorKwhPerM3H,air.airflowM3H,air.indicatorReference,air.airflowReference,air.scope],AIR_TREATMENT_FLOATS,options,1n);
  const evidence = s.thermalBridgeCorrection;
  if (evidence !== null) {
    await write(out, "din18599_bridge_correction", [1n, choice(evidence.category,["A","B"] as const), evidence.coverageConfirmed ? 1n : 0n], [], options, 1n);
    for (const [position, bridge] of evidence.bridges.entries()) {
      await write(out, "din18599_bridge_evidence", [1n,BigInt(position),bridge.id,bridge.source,bridge.lengthM,bridge.actualPsiWMk,bridge.referencePsiWMk], BRIDGE_FLOATS, options);
    }
  }
  return out.finish();
}

/** 📥️ Reconstructs complete subjects after exact words, mandatory systems, climate months, child identity, choices and ordinals agree. */
export async function din18599SnapshotFromSqliteDatabase(database:SqliteDatabase,options:ArtifactSqliteOptions={}):Promise<Din18599SqliteSnapshot>{
 const tables=await artifactSqliteTables(database,sql,options),d=await one(tables[0]!,11,DOCUMENT_FLOATS,options,false),c=await one(tables[1]!,7,[],options),h=await one(tables[4]!,7,HEATING_FLOATS,options),w=await one(tables[5]!,7,DHW_FLOATS,options),v=await one(tables[6]!,5,VENTILATION_FLOATS,options);await one(tables[7]!,2,[],options);const plants=await entities(tables[8]!,4,PLANT_FLOATS,options);if(plants.size>1||plants.size===1&&!plants.has(1n))throw Error("DIN18599 optional plant must have identity one");const p=plants.get(1n);if(p&&artifactSqliteInteger(p,1)!==1n)throw Error("DIN18599 plant has a foreign cooling system");const l=await one(tables[9]!,3,LIGHTING_FLOATS,options),r=await one(tables[10]!,5,RENEWABLES_FLOATS,options);const months=await entities(tables[11]!,4,CLIMATE_FLOATS,options);if(months.size!==12)throw Error("DIN18599 climate requires exactly the twelve calendar months");const climate:{thetaEC:Binary64[];gHWM2:Binary64[]}={thetaEC:[],gHWM2:[]};for(let month=1n;month<=12n;month++){const row=months.get(month);if(!row||artifactSqliteInteger(row,1)!==1n)throw Error("DIN18599 climate month is missing or has a foreign document");climate.thetaEC.push(readBinary64(row,2,CLIMATE_FLOATS));climate.gHWM2.push(readBinary64(row,3,CLIMATE_FLOATS))}
  const pvRecords = await entities(tables[12]!, 5, PV_MONTHLY_FLOATS, options);
  const pvMonths = await entities(tables[13]!, 3, PV_MONTH_FLOATS, options);
  let pvMonthly: SqlitePvMonthlyEvidence | null = null;
  if (pvRecords.size || pvMonths.size) {
    const parent = pvRecords.get(1n);
    if (!parent || pvRecords.size !== 1 || artifactSqliteInteger(parent, 1) !== 1n || pvMonths.size !== 12) {
      throw Error("DIN18599 PV evidence requires exactly twelve calendar months and a valid renewables owner");
    }
    const planeIrradiationKwhM2: Binary64[] = [];
    for (let month = 1n; month <= 12n; month++) {
      const row = pvMonths.get(month);
      if (!row || artifactSqliteInteger(row, 1) !== 1n) throw Error("DIN18599 PV calendar month is missing or has a foreign owner");
      planeIrradiationKwhM2.push(readBinary64(row, 2, PV_MONTH_FLOATS));
    }
    pvMonthly = {
      meanPeakPowerKw: readBinary64(parent, 2, PV_MONTHLY_FLOATS),
      performanceFactor: readBinary64(parent, 3, PV_MONTHLY_FLOATS),
      operatingMode: choice(artifactSqliteText(parent,4),["siteUse","fullGridExport"] as const),
      planeIrradiationKwhM2,
    };
  }
  const winds = await entities(tables[17]!,8,WIND_FLOATS,options);
  const windMonths = await entities(tables[18]!,3,PV_MONTH_FLOATS,options);
  const windClasses = await entities(tables[19]!,5,WIND_CLASS_FLOATS,options);
  let windProduction: Din18599SqliteWind | null = null;
  if (winds.size || windMonths.size || windClasses.size) {
    const parent=winds.get(1n);
    if (!parent || winds.size!==1 || artifactSqliteInteger(parent,1)!==1n || windMonths.size!==12) throw Error("DIN18599 wind evidence requires one owner and twelve months");
    const near=artifactSqliteInteger(parent,2);
    if (near!==0n && near!==1n) throw Error("DIN18599 wind scope is not boolean");
    const speeds:Binary64[]=[];
    for(let month=1n;month<=12n;month++){const row=windMonths.get(month);if(!row || artifactSqliteInteger(row,1)!==1n)throw Error("DIN18599 wind month is missing or has a foreign owner");speeds.push(readBinary64(row,2,PV_MONTH_FLOATS))}
    const powerClasses:Din18599SqliteWind["powerClasses"]=[];
    for(const row of await ordered(windClasses.values(),options)) powerClasses.push({upperMps:ieee754IsNull(row,3,WIND_CLASS_FLOATS)?null:readBinary64(row,3,WIND_CLASS_FLOATS),netPowerKw:readBinary64(row,4,WIND_CLASS_FLOATS)});
    windProduction={nearBuilding:near===1n,hubHeightM:readBinary64(parent,3,WIND_FLOATS),heightExponent:readBinary64(parent,4,WIND_FLOATS),ratedPowerKw:readBinary64(parent,5,WIND_FLOATS),windSpeedAt10mMps:speeds,windSource:artifactSqliteText(parent,6),powerSource:artifactSqliteText(parent,7),powerClasses};
  }
  const cogenerations=await entities(tables[22]!,10,COGENERATION_FLOATS,options); let heatLedCogeneration:Din18599SqliteRenewables["heatLedCogeneration"]=null;
  if(cogenerations.size){const e=cogenerations.get(1n);if(!e||cogenerations.size!==1||artifactSqliteInteger(e,1)!==1n)throw Error("DIN18599 cogeneration evidence has no valid owner");const flag=artifactSqliteInteger(e,2);if(flag!==0n&&flag!==1n)throw Error("DIN18599 cogeneration scope is not boolean");heatLedCogeneration={heatLed:flag===1n,annualDeliveredHeatKwh:readBinary64(e,3,COGENERATION_FLOATS),networkEfficiency:readBinary64(e,4,COGENERATION_FLOATS),cogenerationHeatShare:readBinary64(e,5,COGENERATION_FLOATS),electricityToHeatRatio:readBinary64(e,6,COGENERATION_FLOATS),cogenerationTotalEfficiency:readBinary64(e,7,COGENERATION_FLOATS),peakHeatEfficiency:readBinary64(e,8,COGENERATION_FLOATS),reference:artifactSqliteText(e,9)};}
  const bridgeParents = await entities(tables[14]!, 4, [], options);
  const bridgeRows = await entities(tables[15]!, 8, BRIDGE_FLOATS, options);
  let thermalBridgeCorrection: Din18599SqliteSnapshot["thermalBridgeCorrection"] = null;
  if (bridgeParents.size || bridgeRows.size) {
    const parent = bridgeParents.get(1n);
    if (!parent || bridgeParents.size !== 1 || artifactSqliteInteger(parent,1) !== 1n) throw Error("DIN18599 bridge evidence has no valid owner");
    const coverage = artifactSqliteInteger(parent,3);
    if (coverage !== 0n && coverage !== 1n) throw Error("DIN18599 bridge coverage is not boolean");
    const bridges: NonNullable<Din18599SqliteSnapshot["thermalBridgeCorrection"]>["bridges"] = [];
    for (const row of await ordered(bridgeRows.values(), options)) {
      bridges.push({ id: artifactSqliteText(row,3), source: artifactSqliteText(row,4), lengthM: readBinary64(row,5,BRIDGE_FLOATS), actualPsiWMk: readBinary64(row,6,BRIDGE_FLOATS), referencePsiWMk: ieee754IsNull(row,7,BRIDGE_FLOATS) ? null : readBinary64(row,7,BRIDGE_FLOATS) });
    }
    thermalBridgeCorrection = {category:choice(artifactSqliteText(parent,2),["A","B"] as const),coverageConfirmed:coverage===1n,bridges};
  }
 const airRecords=await entities(tables[16]!,9,AIR_TREATMENT_FLOATS,options);
 if(airRecords.size>1 || (airRecords.size===1 && (!airRecords.has(1n) || artifactSqliteInteger(airRecords.get(1n)!,1)!==1n))) throw Error("DIN18599 air treatment has a foreign owner");
 const ar=airRecords.get(1n);
 const airTreatmentEvidence=ar?{period:artifactSqliteText(ar,2),process:artifactSqliteText(ar,3),indicatorKwhPerM3H:readBinary64(ar,4,AIR_TREATMENT_FLOATS),airflowM3H:readBinary64(ar,5,AIR_TREATMENT_FLOATS),indicatorReference:artifactSqliteText(ar,6),airflowReference:artifactSqliteText(ar,7),scope:artifactSqliteText(ar,8)}:null;
 const facades=await entities(tables[20]!,9,FACADE_FLOATS,options),rooms=await entities(tables[21]!,7,ROOM_INDEX_FLOATS,options);const zones:Din18599SqliteZone[]=[];for(const z of await ordered((await entities(tables[2]!,18,ZONE_FLOATS,options)).values(),options)){await checkpoint(options,zones.length,0);const id=artifactSqliteInteger(z,0),facade=facades.get(id),room=rooms.get(id);if(facade&&artifactSqliteInteger(facade,1)!==id||room&&artifactSqliteInteger(room,1)!==id)throw Error("DIN18599 lighting evidence has a foreign zone");facades.delete(id);rooms.delete(id);const extension=facade?artifactSqliteInteger(facade,7):0n;if(extension!==0n&&extension!==1n)throw Error("DIN18599 façade extension is not boolean");zones.push({facadeDaylight:facade?{roomDepthM:readBinary64(facade,2,FACADE_FLOATS),roomWidthM:readBinary64(facade,3,FACADE_FLOATS),openingWidthM:readBinary64(facade,4,FACADE_FLOATS),lintelHeightM:readBinary64(facade,5,FACADE_FLOATS),workPlaneHeightM:readBinary64(facade,6,FACADE_FLOATS),allowExtendedDepth:extension===1n,reference:artifactSqliteText(facade,8)}:null,lightingRoomIndex:room?{roomLengthM:readBinary64(room,2,ROOM_INDEX_FLOATS),roomWidthM:readBinary64(room,3,ROOM_INDEX_FLOATS),luminaireHeightM:readBinary64(room,4,ROOM_INDEX_FLOATS),workPlaneHeightM:readBinary64(room,5,ROOM_INDEX_FLOATS),reference:artifactSqliteText(room,6)}:null,id:artifactSqliteText(z,3),labelEn:artifactSqliteText(z,4),labelDe:artifactSqliteText(z,5),usageProfile:choice(artifactSqliteText(z,6),["WFH","Office","School"]as const),areaM2:readBinary64(z,7,ZONE_FLOATS),volumeM3:readBinary64(z,8,ZONE_FLOATS),thetaIHeatC:readBinary64(z,9,ZONE_FLOATS),thetaICoolC:readBinary64(z,10,ZONE_FLOATS),occupants:readUnsigned(z,11),internalGainsWM2:readBinary64(z,12,ZONE_FLOATS),lightingPowerWM2:readBinary64(z,13,ZONE_FLOATS),thermalMassClass:choice(artifactSqliteText(z,14),["Light","Medium","Heavy","Custom"]as const),cWirkWhM2k:readBinary64(z,15,ZONE_FLOATS),fanSchedule:z.values[16]===null?null:choice(artifactSqliteText(z,16),["individualOffice2018","groupOffice2018","classroomOrKindergarten2018"] as const),occupancyProfile:z.values[17]===null?null:choice(artifactSqliteText(z,17),["individualOffice2018","groupOffice2018","openPlanOffice2018","meetingAndSeminar2018","serviceCounterHall2018","retail2018","refrigeratedFoodRetail2018","schoolClassroom2018","lectureHallAuditorium2018","patientBedroom2018","hotelRoom2018","canteen2018","restaurant2018","commercialKitchen2018","kitchenSupport2018","washrooms2018","otherOccupiedRoom2018","ancillaryRoom2018","circulation2018","storageTechnicalArchive2018","dataCentre2018","industrialHeavyWork2018","industrialMediumWork2018","industrialLightWork2018","spectatorArea2018","theatreFoyer2018","theatreStage2018","exhibitionAndCongress2018","museumConservation2018","libraryReading2018","libraryOpenAccess2018","libraryStorage2018","sportsHall2018","privateCarPark2018","publicCarPark2018","sauna2018","fitness2018","laboratory2018","diagnosisTreatment2018","specialistCare2018","generalCareCirculation2018","healthcarePractice2018","logisticsHall2018"] as const)})}
 if(facades.size||rooms.size)throw Error("DIN18599 lighting evidence has a missing zone");
 const elements:Din18599SqliteElement[]=[];for(const e of await ordered((await entities(tables[3]!,16,ELEMENT_FLOATS,options)).values(),options)){await checkpoint(options,elements.length,0);elements.push({id:artifactSqliteText(e,3),labelEn:artifactSqliteText(e,4),labelDe:artifactSqliteText(e,5),kind:choice(artifactSqliteText(e,6),["Wall","Roof","Floor","Door","Window","CurtainWall","RoofGlazing","RoofDome","GlazedDoor","GroundSlabPerimeter","GroundSlabInterior","RoofWindow","RooflightStrip"]as const),zoneId:artifactSqliteText(e,7),areaM2:readBinary64(e,8,ELEMENT_FLOATS),uValueWM2k:readBinary64(e,9,ELEMENT_FLOATS),orientationDeg:readBinary64(e,10,ELEMENT_FLOATS),tiltDeg:readBinary64(e,11,ELEMENT_FLOATS),gValue:readBinary64(e,12,ELEMENT_FLOATS),fc:readBinary64(e,13,ELEMENT_FLOATS),transparentAreaRatio:ieee754IsNull(e,14,ELEMENT_FLOATS)?null:readBinary64(e,14,ELEMENT_FLOATS),adjacency:choice(artifactSqliteText(e,15),["Outdoor","Ground","Unheated","Heated","UnheatedAttic"]as const)})}
 const statedZeros:NonNullable<Din18599SqliteSnapshot["statedZeros"]>=[];for(const row of await ordered((await entities(tables[23]!,5,[],options)).values(),options))statedZeros.push({path:artifactSqliteText(row,3),reason:artifactSqliteText(row,4)});
 if(new Set(statedZeros.map(row=>row.path)).size!==statedZeros.length)throw Error("DIN18599 states one zero twice");
 const snapshot:Din18599SqliteSnapshot={buildingCategory:choice(artifactSqliteText(d,1),["Residential","NonResidential"]as const),attachment:choice(artifactSqliteText(d,2),["Detached","SemiDetached","EndTerrace","MidTerrace"]as const),useClass:choice(artifactSqliteText(d,3),["Residential","Office","School","ResidentialUpToTwoDwellings","ResidentialMultifamily"]as const),method:choice(artifactSqliteText(d,4),["DetailedMonthly","Tabular"]as const),netFloorAreaM2:readBinary64(d,5,DOCUMENT_FLOATS),heatedVolumeM3:readBinary64(d,6,DOCUMENT_FLOATS),gegQpFactor:readBinary64(d,7,DOCUMENT_FLOATS),deltaUWbWM2k:readBinary64(d,8,DOCUMENT_FLOATS),thermalBridgeCorrection,airTreatmentEvidence,automationClass:choice(artifactSqliteText(d,9),["A","B","C","D"]as const),constructionState:choice(artifactSqliteText(d,10),["NewBuilding","ExistingBuilding"]as const),zones,elements,heating:{generationEfficiency:readBinary64(h,2,HEATING_FLOATS),distributionEfficiency:readBinary64(h,3,HEATING_FLOATS),storageEfficiency:readBinary64(h,4,HEATING_FLOATS),transferEfficiency:readBinary64(h,5,HEATING_FLOATS),energyCarrier:artifactSqliteText(h,6)},dhw:{dwellingCount:readUnsigned(w,6),specificDemandKwhPersonA:readBinary64(w,2,DHW_FLOATS),storageLossKwhA:readBinary64(w,3,DHW_FLOATS),distributionLossKwhA:readBinary64(w,4,DHW_FLOATS),energyCarrier:artifactSqliteText(w,5)},ventilation:{airflowM3H:readBinary64(v,2,VENTILATION_FLOATS),heatRecoveryEta:readBinary64(v,3,VENTILATION_FLOATS),fanPowerW:readBinary64(v,4,VENTILATION_FLOATS)},cooling:{plant:p?{eer:readBinary64(p,2,PLANT_FLOATS),energyCarrier:artifactSqliteText(p,3)}:null},lighting:{controlFactor:readBinary64(l,2,LIGHTING_FLOATS)},renewables:{pvAreaM2:readBinary64(r,2,RENEWABLES_FLOATS),pvEfficiency:readBinary64(r,3,RENEWABLES_FLOATS),solarThermalKwhA:readBinary64(r,4,RENEWABLES_FLOATS),pvMonthly,windProduction,heatLedCogeneration},climate,climateTable:{childId:artifactSqliteText(c,2),target:{artifactId:artifactSqliteText(c,3),dialect:{artifactKind:artifactSqliteText(c,4),standard:artifactSqliteText(c,5),subset:artifactSqliteText(c,6)}}},...(statedZeros.length>0?{statedZeros}:{})};await artifactSqliteCheckpoint(options,"reconstructSnapshot",1,1);return snapshot;
}
