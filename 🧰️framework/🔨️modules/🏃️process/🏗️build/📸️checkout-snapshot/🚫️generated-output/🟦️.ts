/** 🚫️ Whether a workspace-relative `/` path ends in one of the declared generated output directory shapes (`*` matches one segment): a build output is rebuilt by the build and never an input of it, so a snapshot that is taken to build from source leaves it out and copies the sources only. Pure.
 * @see ../🧬️schema/🔣️.json
 * @see ./🧪️tests/🔣️.json */
export function generatedOutputDirectoryV1(path:string,shapes:readonly(readonly string[])[]):boolean{
 const parts=path.split("/");
 return shapes.some(shape=>parts.length>=shape.length&&shape.every((part,index)=>part==="*"||part===parts[parts.length-shape.length+index]));
}
