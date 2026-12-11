const only = (process.env.HTO_SOURCES ?? "").split(",").filter(Boolean);
export default { root: "C:/semio", test: { environment: "node", include: [], includeSource: only, exclude: ["**/node_modules/**", ".cache/**"], testTimeout: 60000, passWithNoTests: false } };
