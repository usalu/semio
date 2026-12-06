// 🔬️ Tests of the codebase domain, split out of the pre-split godfile suite.

package codebase

import (
	json "encoding/json"
	os "os"
	filepath "path/filepath"
	slices "slices"
	strings "strings"
	testing "testing"

	model "github.com/usalu/semio/repo/model"
	statutes "github.com/usalu/semio/repo/statutes"
	workspace "github.com/usalu/semio/repo/workspace"
	sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

const statuteFixtureRoot = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures"

func TestOrderedInventory(t *testing.T) {
	raw, err := os.ReadFile(sandbox.OriginPath("..", "..", "..", "🗂️codebase", "🧪️tests", "🧫️fixtures", "ordered-inventory.json"))
	if err != nil {
		t.Fatal(err)
	}
	var fixture struct{ Ignore, Files, Visible []string }
	if err := json.Unmarshal(raw, &fixture); err != nil {
		t.Fatal(err)
	}
	root := t.TempDir()
	for _, name := range fixture.Files {
		path := filepath.Join(root, filepath.FromSlash(name))
		if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, nil, 0644); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.WriteFile(filepath.Join(root, ".gitignore"), []byte(strings.Join(fixture.Ignore, "\n")), 0644); err != nil {
		t.Fatal(err)
	}
	files, err := workspace.GlobByExtension(root, "**/*", []string{"rs"}, nil, true)
	if err != nil || !slices.Equal(files, fixture.Visible) {
		t.Fatalf("extension inventory %v, %v", files, err)
	}
	files = nil
	err = workspace.VisitConsideredPaths(root, "", "", false, func() bool { return true }, func(path string) bool {
		files = append(files, path)
		return true
	})
	if err != nil || !slices.Equal(files, fixture.Visible) {
		t.Fatalf("considered inventory %v, %v", files, err)
	}
	for _, scope := range []string{"../other", "x/../other", "pkg/../pkg", "./pkg", "/pkg"} {
		err := workspace.VisitConsideredPaths(root, scope, "", false, func() bool { return true }, func(path string) bool {
			t.Errorf("invalid scope %q emitted %q", scope, path)
			return false
		})
		if err != nil {
			t.Fatal(err)
		}
	}
}

// 🏗️TestGroupedBundleDiscovery reads the shared nested technology and bundle vectors.
func TestGroupedBundleDiscovery(t *testing.T) {
	raw, err := os.ReadFile(sandbox.OriginPath("..", "..", "..", "🗂️codebase", "🧪️tests", "🧫️fixtures", "grouped-bundles.json"))
	if err != nil {
		t.Fatal(err)
	}
	var fixture struct {
		Entries      []struct{ Path, Content string }
		Technologies []string
		Bundles      []struct {
			Name, Root, Kind, SourceRoot string
			Tags                         []string
		}
		Lookup []struct {
			Path string
			Name *string
		}
	}
	if err := json.Unmarshal(raw, &fixture); err != nil {
		t.Fatal(err)
	}
	root := sandbox.NewRepository(t)
	for _, row := range fixture.Entries {
		path := filepath.Join(root, filepath.FromSlash(row.Path))
		if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, []byte(row.Content), 0644); err != nil {
			t.Fatal(err)
		}
	}
	context := NewCodebaseContext(root)
	context.LoadBundles()
	names := make([]string, 0, len(context.Technologies))
	for _, technology := range context.Technologies {
		names = append(names, technology.Name)
	}
	if !slices.Equal(names, fixture.Technologies) {
		t.Fatalf("technologies: %v", names)
	}
	if len(context.Bundles) != len(fixture.Bundles) {
		t.Fatalf("bundles: %v", context.Bundles)
	}
	for i, want := range fixture.Bundles {
		got := context.Bundles[i]
		if got.Name != want.Name || got.Root != want.Root || string(got.Kind) != want.Kind || got.SourceRoot != want.SourceRoot || !slices.Equal(got.Tags, want.Tags) {
			t.Fatalf("got %+v, want %+v", got, want)
		}
	}
	for _, want := range fixture.Lookup {
		name, _, ok := context.GetBundleInfo(want.Path)
		if want.Name == nil {
			if ok {
				t.Fatalf("%s unexpectedly owned by %s", want.Path, name)
			}
		} else if !ok || name != model.NormalizeBundleLabel(*want.Name) {
			t.Fatalf("%s: got %s, expected %s", want.Path, name, *want.Name)
		}
	}
}

// 🧫️withStatuteFixtures materialises the statutes module's shared fixtures inside a repository this test owns and binds it as the root.
func withStatuteFixtures(t *testing.T) string {
	t.Helper()
	root := sandbox.NewRepository(t)
	sandbox.CopyTree(t, sandbox.OriginPath("..", "..", "..", "📜️statutes", "🧪️tests", "🧫️fixtures"), filepath.Join(root, filepath.FromSlash(statuteFixtureRoot)))
	return root
}

func TestFolderURIFollowsTheContextRootNotTheAmbientRoot(t *testing.T) {
	sandbox.NewRepository(t)
	own := t.TempDir()
	path := "tools/build.ts"
	os.MkdirAll(filepath.Join(own, "tools"), 0755)
	os.WriteFile(filepath.Join(own, path), []byte("#!/usr/bin/env tsx\nconsole.log('build');\n"), 0644)
	ctx := NewCodebaseContext(own)
	if got, want := ctx.FolderURI(path), ctx.FileURI(path); got != want {
		t.Errorf("FolderURI(%q) = %q, want the context-root result %q", path, got, want)
	}
}

func TestFileHeaderId(t *testing.T) {
	tests := []struct {
		name string
		path string
		want string
	}{
		{"config json", "tsconfig.json", model.EmojiText(model.EmojiFileConfig) + "tsconfig"},
		{"docs md", "README.md", model.EmojiText(model.EmojiFileDocs) + "readme"},
		{"script sh", "build.sh", model.EmojiText(model.EmojiFileScript) + "build"},
		{"script bash", "deploy.bash", model.EmojiText(model.EmojiFileScript) + "deploy"},
		{"script ps1", "setup.ps1", model.EmojiText(model.EmojiFileScript) + "setup"},
		{"resource png", "🖼️logo.png", model.EmojiText(model.EmojiFileResource) + workspace.Flat("🖼️logo")},
		{"license", "LICENSE.md", model.EmojiText(model.EmojiFileLicense) + "license"},
	}
	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			got := FileHeaderId(tt.path)
			if got != tt.want {
				t.Errorf("FileHeaderId(%q) = %q, want %q", tt.path, got, tt.want)
			}
		})
	}

	t.Run("shebang ts file becomes script", func(t *testing.T) {
		tmpDir := sandbox.NewRepository(t)

		filePath := "tools/build.ts"
		absPath := filepath.Join(tmpDir, filePath)
		os.MkdirAll(filepath.Dir(absPath), 0755)
		os.WriteFile(absPath, []byte("#!/usr/bin/env tsx\nconsole.log('build');\n"), 0644)

		got := FileHeaderId(filePath)
		baseName := filepath.Base(filePath)
		want := model.EmojiText(model.EmojiFolderOrg) + "tools" + model.EmojiText(model.EmojiFileScript) + workspace.Flat(strings.TrimSuffix(baseName, filepath.Ext(baseName)))
		if got != want {
			t.Errorf("FileHeaderId(%q) with shebang = %q, want %q", filePath, got, want)
		}
	})

	t.Run("shebang py file becomes script", func(t *testing.T) {
		tmpDir := sandbox.NewRepository(t)

		filePath := "scripts/run.py"
		absPath := filepath.Join(tmpDir, filePath)
		os.MkdirAll(filepath.Dir(absPath), 0755)
		os.WriteFile(absPath, []byte("#!/usr/bin/env python3\nprint('hello')\n"), 0644)

		got := FileHeaderId(filePath)
		baseName := filepath.Base(filePath)
		want := model.EmojiText(model.EmojiFolderOrg) + "scripts" + model.EmojiText(model.EmojiFileScript) + workspace.Flat(strings.TrimSuffix(baseName, filepath.Ext(baseName)))
		if got != want {
			t.Errorf("FileHeaderId(%q) with shebang = %q, want %q", filePath, got, want)
		}
	})

	t.Run("code ts without shebang stays code", func(t *testing.T) {
		tmpDir := sandbox.NewRepository(t)

		filePath := "src/index.ts"
		absPath := filepath.Join(tmpDir, filePath)
		os.MkdirAll(filepath.Dir(absPath), 0755)
		os.WriteFile(absPath, []byte("export const x = 1;\n"), 0644)

		got := FileHeaderId(filePath)
		baseName := filepath.Base(filePath)
		want := model.EmojiText(model.EmojiFolderOrg) + "src" + model.EmojiText(model.EmojiFileCode) + workspace.Flat(strings.TrimSuffix(baseName, filepath.Ext(baseName)))
		if got != want {
			t.Errorf("FileHeaderId(%q) without shebang = %q, want %q", filePath, got, want)
		}
	})

	t.Run("nonexistent code file stays code", func(t *testing.T) {
		got := FileHeaderId("nonexistent/file.ts")
		want := model.EmojiText(model.EmojiFolderOrg) + "nonexistent" + model.EmojiText(model.EmojiFileCode) + workspace.Flat("file")
		if got != want {
			t.Errorf("FileHeaderId for nonexistent file = %q, want %q", got, want)
		}
	})
}

func TestFixNonAutofixableNotFixed(t *testing.T) {
	withStatuteFixtures(t)

	bundles := LoadBundles()
	path := "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-invalid/🟦️.tsx"
	scope := workspace.Scope{Kind: workspace.ScopeFile, FilePath: path}
	ctx := statutes.NewPolicyContextWithFiles(scope, bundles, []string{path})
	breachs, err := statutes.CheckPoliciesWithContext(ctx, []string{"code"})
	if err != nil {
		t.Fatalf("policy check failed: %v", err)
	}

	for _, v := range breachs {
		info := v.Kind.Info()
		if v.Autofixable() != info.Autofixable {
			t.Errorf("breach %s: Autofixable() = %v, Info().Autofixable = %v", v.Kind, v.Autofixable(), info.Autofixable)
		}
	}

	autofixableKinds := []model.Statute{
		model.BreachCodeFileWrongLicense,
	}
	counts := map[model.Statute]int{}
	for _, v := range breachs {
		counts[v.Kind]++
	}
	for _, kind := range autofixableKinds {
		if counts[kind] == 0 {
			t.Errorf("expected autofixable statute %s to be detected", kind)
		}
		if !kind.Info().Autofixable {
			t.Errorf("statute %s should be autofixable", kind)
		}
	}
	nonAutofixableKinds := []model.Statute{
		model.BreachCodeFileMissingContributors,
		model.BreachCodeSectionMissingStartName,
		model.BreachCodeSectionOrphanDefinition,
	}
	for _, kind := range nonAutofixableKinds {
		if counts[kind] == 0 {
			t.Errorf("expected non-autofixable statute %s to be detected", kind)
		}
		if kind.Info().Autofixable {
			t.Errorf("statute %s should not be autofixable", kind)
		}
	}
}

func TestFixtureBreachsGroupedInline(t *testing.T) {
	withStatuteFixtures(t)
	path := "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-invalid/🟦️.tsx"
	bundles := LoadBundles()
	scope := workspace.Scope{Kind: workspace.ScopeFile, FilePath: path}
	ctx := statutes.NewPolicyContextWithFiles(scope, bundles, []string{path})
	breachs, err := statutes.CheckPoliciesWithContext(ctx, []string{"code"})
	if err != nil {
		t.Fatalf("fixture policy check failed: %v", err)
	}
	if len(breachs) == 0 {
		t.Fatal("expected fixture breachs")
	}
	counts := map[model.Statute]int{}
	for _, v := range breachs {
		counts[v.Kind]++
	}
	required := []model.Statute{
		model.BreachCodeSectionMissingSummary,
		model.BreachCodeSectionOrphanDefinition,
	}
	for _, kind := range required {
		if counts[kind] == 0 {
			t.Fatalf("expected statute %s", kind)
		}
	}
}

func TestFixtureBreachsByLanguage(t *testing.T) {
	withStatuteFixtures(t)
	bundles := LoadBundles()
	fixtures := []struct {
		path          string
		requiredKinds []model.Statute
	}{
		{
			path:          "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-invalid/🐍️.py",
			requiredKinds: []model.Statute{model.BreachCodeDefMissingSummary},
		},
		{
			path:          "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-invalid/🔷️.cs",
			requiredKinds: []model.Statute{model.BreachCodeSectionMissingSummary},
		},
		{
			path:          "🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-invalid/🐹️.go",
			requiredKinds: []model.Statute{model.BreachCodeSectionMissingSummary},
		},
	}
	for _, fixture := range fixtures {
		scope := workspace.Scope{Kind: workspace.ScopeFile, FilePath: fixture.path}
		ctx := statutes.NewPolicyContextWithFiles(scope, bundles, []string{fixture.path})
		breachs, err := statutes.CheckPoliciesWithContext(ctx, []string{"code"})
		if err != nil {
			t.Fatalf("fixture policy check failed for %s: %v", fixture.path, err)
		}
		if len(breachs) == 0 {
			t.Fatalf("expected fixture breachs for %s", fixture.path)
		}
		counts := map[model.Statute]int{}
		for _, v := range breachs {
			counts[v.Kind]++
		}
		for _, kind := range fixture.requiredKinds {
			if counts[kind] == 0 {
				t.Fatalf("expected statute %s in %s", kind, fixture.path)
			}
		}
	}
	clean := []string{
		"🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-fixed/🟦️.tsx",
		"🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-fixed/🐍️.py",
		"🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-fixed/🔷️.cs",
		"🧰️framework/🛍️products/🦑️repo/🔨️modules/📜️statutes/🧪️tests/🧫️fixtures/📁️some/📁️folder/🧪️file-fixed/🐹️.go",
	}
	for _, path := range clean {
		scope := workspace.Scope{Kind: workspace.ScopeFile, FilePath: path}
		ctx := statutes.NewPolicyContextWithFiles(scope, bundles, []string{path})
		breachs, err := statutes.CheckPoliciesWithContext(ctx, []string{"code"})
		if err != nil {
			t.Fatalf("fixture policy check failed for %s: %v", path, err)
		}
		if len(breachs) != 0 {
			for _, v := range breachs {
				t.Logf("breach in %s: kind=%s scope=%s line=%d summary=%s", path, v.Kind, v.Scope, v.Line, v.Summary)
			}
			t.Fatalf("expected no breachs for %s, got %d", path, len(breachs))
		}
	}
}
