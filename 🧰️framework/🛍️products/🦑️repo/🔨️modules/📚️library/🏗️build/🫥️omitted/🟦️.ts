import list from "./🔣️.json" with {type:"json"};

/** 🫥️ The folders a copy of the checkout leaves out and the exceptions below them (`./🧬️schema/🔣️.json`). */
export type OmittedFoldersV1=Readonly<{version:1;omitted:readonly string[];needed:readonly string[];outputFolder:string}>;
/** 🫥️ The declared list. */
export const OMITTED_FOLDERS_V1:OmittedFoldersV1=Object.freeze(list as OmittedFoldersV1);
/** 📍️ Where the list is changed, relative to the checkout. */
export const OMITTED_FOLDERS_FILE_V1="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🫥️omitted/🔣️.json";

/** 🙈️ Whether `path` lies below a folder that is left out (the folder itself does not). */
export const omittedBelowV1=(path:string,rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):boolean=>rule.omitted.some(folder=>path.startsWith(folder+"/"));

/** 🪃️ What must be copied although it lies below a left-out folder: the needed exceptions and, for every named path below one, its own folder (the path itself when it lies directly in the left-out folder). */
export function omittedMirrorsV1(paths:readonly string[],rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):readonly string[]{
 const found=new Set<string>(rule.needed);
 for(const path of paths)if(omittedBelowV1(path,rule)){const folder=path.slice(0,path.lastIndexOf("/"));found.add(rule.omitted.includes(folder)?path:folder);}
 return [...found].sort();
}

/** 🧯️ The paths below a left-out folder that the output lines of a program report as not found. */
export function omittedFailuresV1(lines:readonly string[],rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):readonly string[]{
 const found=new Set<string>();
 for(const line of lines)if(/ENOENT|No such file or directory/u.test(line))for(const folder of rule.omitted){
  const at=line.indexOf(folder+"/");
  if(at>=0)found.add(line.slice(at).split(/['"`]|: | \(/u)[0]!.trimEnd());
 }
 return [...found].sort();
}

/** 🔖️ The paths below a left-out folder that a source text names literally. */
export function omittedNamedPathsV1(text:string,rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):readonly string[]{
 const found=new Set<string>();
 for(const match of text.matchAll(/["'`/]((?:\.[^"'`$\n\\]*?)\/[^"'`$\n\\]*)/gu)){
  const path=match[1]!.replace(/\/+$/u,"");
  if(omittedBelowV1(path,rule)&&!path.split("/").includes(".."))found.add(path);
 }
 return [...found].sort();
}

/** 🗑️ The output folders among those paths, so they can be created empty before a program expects them. */
export function omittedOutputFoldersV1(text:string,rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):readonly string[]{
 return [...new Set(omittedNamedPathsV1(text,rule).flatMap(path=>{const parts=path.split("/"),at=parts.indexOf(rule.outputFolder);return at>0?[parts.slice(0,at+1).join("/")]:[];}))].sort();
}

/** 🎫️ Whether a literal path is deep enough to be a folder of one record (four segments below its left-out folder, as year, month, day and ticket). */
export const omittedRecordFolderV1=(path:string,rule:OmittedFoldersV1=OMITTED_FOLDERS_V1):boolean=>rule.omitted.some(folder=>path.startsWith(folder+"/")&&path.slice(folder.length+1).split("/").length>=4);
