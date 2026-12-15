/** 🩺️ Requires that every named browser executable of the registry loaded through `load` exists, is executable and meets the host requirements of its JavaScript binding. */
declare function verifyBrowserExecutables(load:(specifier:string)=>any,moduleName:string,names:readonly string[]):Promise<void>;
export = verifyBrowserExecutables;
