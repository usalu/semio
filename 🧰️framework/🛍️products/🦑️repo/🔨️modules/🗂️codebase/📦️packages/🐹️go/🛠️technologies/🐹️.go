// #region 🧲️Header

// 2026 Ueli Saluz <ueli@semio-tech.com>

// 🛠️technologies carries the technology cache, technology and package loading and the file header identifiers.

// #endregion 🧲️Header

package codebase

import (
	json "encoding/json"
	fs "io/fs"
	os "os"
	filepath "path/filepath"
	sort "sort"
	strings "strings"
	sync "sync"
	unicode "unicode"
	utf16 "unicode/utf16"

	model "github.com/usalu/semio/repo/model"
	workspace "github.com/usalu/semio/repo/workspace"
	yaml "github.com/usalu/semio/repo/yaml"
)

// #region 🛠️Technologies

var technologyCache []model.Technology

var technologyCacheLoaded bool

var technologyCacheMutex sync.Mutex

// 📜️InvalidateTechnologyCache MUST clear the cached state to force a reload.
// ✔️InvalidateTechnologyCache invalidates the cached technology cache.
func InvalidateTechnologyCache() {
	technologyCacheMutex.Lock()
	defer technologyCacheMutex.Unlock()
	technologyCacheLoaded = false
	technologyCache = nil
}

// ◾LoadTechnologies MUST return all matching technologies from the data source.
// 📺️LoadTechnologies loads and returns technologies from the data source.
func LoadTechnologies() []model.Technology {
	technologyCacheMutex.Lock()
	defer technologyCacheMutex.Unlock()
	if technologyCacheLoaded {
		return technologyCache
	}
	technologyCache = loadTechnologiesInternal(workspace.GetRootDir())
	technologyCacheLoaded = true
	return technologyCache
}

type technologyCandidate struct {
	path   string
	modern bool
	marker technologyMarker
}

type technologyMarker struct {
	Name   string `yaml:"name"`
	Kind   string `yaml:"kind"`
	Emoji  string `yaml:"emoji"`
	Bundle struct {
		Emoji string `yaml:"emoji"`
	} `yaml:"bundle"`
}

func declaredTechnologyKind(kind string) model.TechnologyKind {
	switch strings.ToLower(kind) {
	case "user":
		return model.TechnologyKindUser
	case "infrastructure":
		return model.TechnologyKindInfrastructure
	case "research":
		return model.TechnologyKindResearch
	default:
		return ""
	}
}

func technologyFrontMatter(path string) (technologyMarker, bool) {
	var marker technologyMarker
	content, err := workspace.ReadTextFile(path)
	if err != nil || !strings.HasPrefix(content, "---") {
		return marker, false
	}
	end := strings.Index(content[3:], "---")
	if end > 0 {
		_ = yaml.Unmarshal([]byte(content[3:3+end]), &marker)
	}
	return marker, true
}

func visibleDirectories(root string) []string {
	entries, _ := os.ReadDir(root)
	var results []string
	for _, entry := range entries {
		name := entry.Name()
		if entry.IsDir() && !strings.HasPrefix(name, ".") && name != "node_modules" && name != "target" && name != "temp" {
			results = append(results, name)
		}
	}
	return results
}

func technologyGroups(root, parent string, candidates *[]technologyCandidate) {
	for _, name := range visibleDirectories(filepath.Join(root, parent)) {
		switch name {
		case "🔨️modules", "🛍️products", "🔌️plugins":
		default:
			continue
		}
		group := filepath.Join(parent, name)
		*candidates = append(*candidates, technologyCandidate{path: group, modern: true})
		for _, child := range visibleDirectories(filepath.Join(root, group)) {
			path := filepath.Join(group, child)
			if len(utf16.Encode([]rune(filepath.Join(root, path)))) > 256 {
				continue
			}
			*candidates = append(*candidates, technologyCandidate{path: path, modern: true})
			technologyGroups(root, path, candidates)
		}
	}
}

type bundleCandidate struct {
	path, name string
	site       bool
}

func bundleRoots(root string, technology technologyCandidate) []bundleCandidate {
	var bundles []bundleCandidate
	for _, child := range visibleDirectories(filepath.Join(root, technology.path)) {
		path := filepath.Join(technology.path, child)
		switch {
		case child == "sites" || technology.modern && (child == "🔨️modules" || child == "🗿️artifacts"):
			for _, member := range visibleDirectories(filepath.Join(root, path)) {
				bundles = append(bundles, bundleCandidate{filepath.Join(path, member), member, child == "sites"})
			}
		case technology.modern && (child == "📦️packages" || child == "🧪️tests" || child == "🧫️fixtures" || child == "🔮️oracles" || child == "🧬️schema"):
			continue
		default:
			bundles = append(bundles, bundleCandidate{path, child, false})
		}
	}
	return bundles
}

type bundleManifest struct {
	SourceRoot string   `json:"sourceRoot"`
	Tags       []string `json:"tags"`
	Kind       string   `json:"bundleKind"`
}

func manifests(root string, bundle *model.Bundle) {
	read := func(name string) (bundleManifest, bool) {
		var manifest bundleManifest
		text, err := os.ReadFile(filepath.Join(root, name))
		if err != nil {
			return manifest, false
		}
		if json.Unmarshal(text, &manifest) != nil {
			return bundleManifest{}, true
		}
		return manifest, true
	}
	plain, hasPlain := read("project.json")
	named, hasNamed := read("📋️project.json")
	local, _ := read("package.json")
	selected := local
	if hasPlain {
		selected = plain
	} else if hasNamed {
		selected = named
	}
	bundle.SourceRoot, bundle.Tags = selected.SourceRoot, selected.Tags
	if bundle.Kind != model.BundleKindSite {
		for _, manifest := range []bundleManifest{local, plain, named} {
			if kind := model.BundleKind(strings.ToLower(manifest.Kind)); kind.IsValid() {
				bundle.Kind = kind
				break
			}
		}
	}
}

func loadTechnologiesInternal(root string) []model.Technology {
	return loadTechnologyInventory(root, true)
}

// 🪪️ InventoryBundles reads bundle identities without walking their packages.
func InventoryBundles(root string) []model.Bundle {
	var bundles []model.Bundle
	for _, technology := range loadTechnologyInventory(root, false) {
		bundles = append(bundles, technology.Bundles...)
	}
	return bundles
}

func loadTechnologyInventory(root string, packages bool) []model.Technology {
	var candidates []technologyCandidate
	for _, name := range visibleDirectories(root) {
		candidates = append(candidates, technologyCandidate{path: name})
		technologyGroups(root, name, &candidates)
	}
	sort.Slice(candidates, func(i, j int) bool {
		return filepath.ToSlash(candidates[i].path) < filepath.ToSlash(candidates[j].path)
	})
	roots := candidates[:0]
	owners := make(map[string]bool)
	for _, candidate := range candidates {
		marker, found := technologyFrontMatter(filepath.Join(root, candidate.path, "README.md"))
		if !found || candidate.modern && (marker.Name == "" || declaredTechnologyKind(marker.Kind) == "") {
			continue
		}
		owners[candidate.path] = true
		candidate.marker = marker
		roots = append(roots, candidate)
	}
	var technologies []model.Technology
	for _, candidate := range roots {
		name := candidate.marker.Name
		if name == "" {
			name = strings.TrimPrefix(candidate.path, "@")
		}
		kind := declaredTechnologyKind(candidate.marker.Kind)
		if kind == "" {
			kind = model.DeriveTechnologyKind(strings.TrimPrefix(candidate.path, "@"))
		}
		agents, _ := technologyFrontMatter(filepath.Join(root, candidate.path, "AGENTS.md"))
		technology := model.Technology{Name: name, Root: filepath.ToSlash(candidate.path), Kind: kind, Emoji: agents.Emoji, Bundles: []model.Bundle{}}
		for _, requested := range bundleRoots(root, candidate) {
			if owners[requested.path] {
				continue
			}
			name := requested.name
			if candidate.modern {
				if result := strings.TrimLeftFunc(name, func(c rune) bool { return !unicode.IsLetter(c) && !unicode.IsNumber(c) }); result != "" {
					name = result
				}
			}
			absolute := filepath.Join(root, requested.path)
			agents, _ := technologyFrontMatter(filepath.Join(absolute, "AGENTS.md"))
			bundle := model.Bundle{Name: technology.Name + "/" + name, Root: filepath.ToSlash(requested.path), TechnologyName: technology.Name, Kind: model.BundleKindLibrary, Emoji: agents.Bundle.Emoji}
			if packages {
				bundle.Packages = loadPackages(absolute)
			}
			if requested.site {
				bundle.Kind = model.BundleKindSite
			}
			manifests(absolute, &bundle)
			technology.Bundles = append(technology.Bundles, bundle.WithTechnology(technology))
		}
		technologies = append(technologies, technology)
	}
	return technologies
}

// 📦️LoadBundles MUST return all matching bundles from the data source.
// 🗄️LoadBundles loads and returns bundles from the data source.
func LoadBundles() []model.Bundle {
	var bundles []model.Bundle
	technologies := LoadTechnologies()
	for _, p := range technologies {
		bundles = append(bundles, p.Bundles...)
	}
	return bundles
}

// 📨️GetTechnologies MUST retrieve the requested value or return an error.
// 🔺️GetTechnologies retrieves and returns the technologies.
func GetTechnologies() []model.Bundle {
	return LoadBundles()
}

// 🟠️loadPackages holds the data fields for a loadPackages record.
func loadPackages(bundleRoot string) []model.Package {
	var packages []model.Package
	filepath.WalkDir(bundleRoot, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return nil
		}

		if d.IsDir() {
			name := d.Name()
			if name == "node_modules" || name == ".git" || name == "bin" || name == "obj" || name == "target" || name == "dist" || name == "build" || name == "__pycache__" || strings.HasPrefix(name, ".") {
				return fs.SkipDir
			}
			return nil
		}

		rel, _ := filepath.Rel(bundleRoot, path)

		name := ""
		version := ""
		kind := ""

		filename := d.Name()
		switch filename {
		case "package.json":
			kind = "npm"
			if content, err := os.ReadFile(path); err == nil {
				var meta struct {
					Name    string `json:"name"`
					Version string `json:"version"`
				}
				json.Unmarshal(content, &meta)
				name = meta.Name
				version = meta.Version
			}
		case "go.mod":
			kind = "go"
			if content, err := os.ReadFile(path); err == nil {
				lines := strings.Split(string(content), "\n")
				if len(lines) > 0 && strings.HasPrefix(lines[0], "module ") {
					name = strings.TrimSpace(strings.TrimPrefix(lines[0], "module "))
				}
			}
		case "Cargo.toml":
			kind = "cargo"
			if content, err := os.ReadFile(path); err == nil {
				lines := strings.Split(string(content), "\n")
				for _, line := range lines {
					if strings.HasPrefix(line, "name =") {
						name = strings.Trim(strings.TrimSpace(strings.TrimPrefix(line, "name =")), "\"")
						break
					}
				}
			}
		case "pyproject.toml":
			kind = "pip"
			if content, err := os.ReadFile(path); err == nil {
				lines := strings.Split(string(content), "\n")
				for _, line := range lines {
					if strings.HasPrefix(line, "name =") {
						name = strings.Trim(strings.TrimSpace(strings.TrimPrefix(line, "name =")), "\"")
						break
					}
				}
			}
		}

		if strings.HasSuffix(filename, ".csproj") {
			kind = "nuget"
			name = strings.TrimSuffix(filename, ".csproj")
		}

		if kind != "" && name != "" {
			packages = append(packages, model.Package{
				Name:    name,
				Version: version,
				Path:    rel,
				Kind:    kind,
			})
		}
		return nil
	})
	return packages
}

// 🔖️FileHeaderId MUST complete the operation successfully.
func FileHeaderId(path string) string {
	kind := model.DeriveFileKind(filepath.Base(path))
	if kind == model.FileKindCode {
		absPath := filepath.Join(workspace.GetRootDir(), path)
		if content, err := os.ReadFile(absPath); err == nil {
			text := string(content)
			if strings.HasPrefix(text, "#!") || strings.HasPrefix(text, "\xEF\xBB\xBF#!") {
				kind = model.FileKindScript
			}
		}
	}
	normalized := workspace.NormalizePath(path)
	dir := filepath.Dir(normalized)
	parentID := ""
	if dir != "." && dir != "" {
		parentID = model.ResolveParentIDFromPath(dir)
	}
	data := map[string]interface{}{"path": normalized, "kind": kind, "parentId": parentID}
	return model.GetArtifactID("file", data)
}

// 🔗️FileHeaderUri MUST return the repo URI for a file path.
// ◾FileHeaderUri returns the artifact URI for the given file path.
func FileHeaderUri(path string) string {
	data := map[string]interface{}{"path": path}
	return model.GetArtifactURI("file", data)
}

// #endregion 🛠️Technologies
