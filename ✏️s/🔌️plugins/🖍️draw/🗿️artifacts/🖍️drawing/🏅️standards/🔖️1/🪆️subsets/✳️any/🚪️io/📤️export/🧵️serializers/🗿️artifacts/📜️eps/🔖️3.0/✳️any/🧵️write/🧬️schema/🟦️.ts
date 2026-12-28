/** 🧬️ EPS byte and semantic limits and the progress one export job reports. */
export type EpsWriteLimits={viewBox:readonly[number,number,number,number];maxOutputBytes:number;maxWork:number};
/** 📊️ `rasterised` counts the scopes that had to become opaque images. */
export type EpsWriteProgress={phase:string;nodes:number;bytes:number;work:number;rasterised:number;done:boolean};
