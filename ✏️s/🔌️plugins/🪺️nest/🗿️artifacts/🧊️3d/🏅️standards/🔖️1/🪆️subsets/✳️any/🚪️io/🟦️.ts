/** 🚪️ nest3d IO: the native DSL and pack codec, STL and OBJ part import, and the layout, packing-list and report exports. */
export const dialect = { artifactKind: "s.nest.nest3d", standard: "1", subset: "*" } as const;
export const importStdioKinds = ["stdio.stl", "stdio.obj"] as const;
export const exportStdioKinds = ["stdio.stl", "stdio.obj", "stdio.csv", "stdio.json", "stdio.txt"] as const;
export const exportForeignFormats = ["3mf"] as const;
export const reportLocales = ["en", "de"] as const;
