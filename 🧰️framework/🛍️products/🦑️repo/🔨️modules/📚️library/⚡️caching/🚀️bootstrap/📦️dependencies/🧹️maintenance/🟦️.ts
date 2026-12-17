/** 🧹️ Global dependency maintenance needs the original checkout's complete binding custody. */
export function dependencyMaintenanceV1(repository:string,original:string,pressure:boolean):{maintenance:boolean;refuse:boolean}{
 const maintenance=repository===original;
 return {maintenance,refuse:!maintenance&&pressure};
}
