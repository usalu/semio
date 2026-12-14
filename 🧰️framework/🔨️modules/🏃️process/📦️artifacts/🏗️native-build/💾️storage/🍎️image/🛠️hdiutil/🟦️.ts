/** 🛠️ The single place that names the macOS disk-image tool; every other module receives the program from here. See https://ss64.com/mac/hdiutil.html */
export const nativeImageHdiutilProgramV1="/usr/bin/hdiutil";
const programs:Readonly<Record<string,string>>=Object.freeze({"disk-image-utility":nativeImageHdiutilProgramV1});
/** 📌️ Resolves the program id an authored schema names (`disk-image-utility`) to its absolute path; an unknown id is refused. The Rust twins pin the same table. See https://ss64.com/mac/hdiutil.html */
export function nativeImageProgramV1(id:string):string{const program=programs[id];if(program===undefined)throw Error("Unknown disk image program id "+id);return program;}
