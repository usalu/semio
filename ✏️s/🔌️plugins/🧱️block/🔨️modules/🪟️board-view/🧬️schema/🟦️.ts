/** 🎚️ Persisted local settings of one Block board window. */
export interface BlockBoardView { x: number; y: number; zoom: number; revision: number; fitted: boolean }
export interface BlockBoardWindowConfig { view: BlockBoardView }
export type BlockBoardWindowConfigMutation = { kind: "set-view"; value: BlockBoardView };
