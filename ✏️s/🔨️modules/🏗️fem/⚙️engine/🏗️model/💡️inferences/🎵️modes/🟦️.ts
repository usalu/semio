/** 🎵️ The vibration and buckling modes of a FEM document: per mode its frequency or load factor and the shape per node. */
export type FemModeShape = { nodeId: string; values: [number, number, number, number, number, number] }[];
export type FemModesInference = { modal: { frequencyHz: number; displacements: FemModeShape }[]; buckling: { sourceId: string; modes: { factor: number; displacements: FemModeShape }[]; error?: string }[] };
