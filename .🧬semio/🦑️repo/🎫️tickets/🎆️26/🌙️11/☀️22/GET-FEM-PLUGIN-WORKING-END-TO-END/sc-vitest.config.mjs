const files = (process.env.SC_TESTS ?? "").split(",").filter(Boolean);
export default { root: "C:/semio", test: { environment: process.env.SC_ENV ?? "jsdom", include: files, exclude: ["**/node_modules/**", ".cache/**"], testTimeout: Number(process.env.SC_TIMEOUT ?? 240000), passWithNoTests: false } };
