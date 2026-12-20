/** 🧬️ Exact Remodeling Report window configuration. */
export interface RemodelingReportWindowConfig {
  reportTable: string;
}

/** 🧬️ A field change to one exact Report window configuration. */
export type RemodelingReportWindowConfigMutation = { kind: "set-report-table"; report_table: string };

/** 🔁️ Applies one Report window configuration mutation. */
export const applyRemodelingReportWindowConfigMutation = (_base: RemodelingReportWindowConfig, mutation: RemodelingReportWindowConfigMutation): RemodelingReportWindowConfig => ({ reportTable: mutation.report_table });
