// 🤖️ Generated from source preservation, retirement and cache policies.
pub(super) const DIGEST_WIDTH: usize = 8;
pub(super) const PREFIXES: &[&str] = &[".p", ".d"];
pub(super) fn generated(component: &str) -> bool {
    matches!(component, "node_modules" | ".git" | ".nx" | ".cache" | ".r" | "target" | "dist" | "📤️dist" | "build" | "out" | "coverage" | "test-results" | "playwright-report" | "storybook-static" | ".venv" | "__pycache__" | "bin" | "obj" | "⚡️cache" | "🗑️generated" | ".lake" | "pkg" | "sealed")
}
