// #region 🧲️Header

// 2025-2026 Ueli Saluz <ueli@semio-tech.com>

// Technology and bundle loading and streaming.

// #endregion 🧲️Header

package client

import (
	"context"
	"encoding/json"
	"fmt"
	command "github.com/usalu/semio/repo/client/internal/command"
	codebase "github.com/usalu/semio/repo/codebase"
	workspace "github.com/usalu/semio/repo/workspace"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"sync"
	"time"
)

var (
	technologyCache       []Technology
	technologyCacheLoaded bool
	technologyCacheMutex  sync.Mutex
)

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
func LoadTechnologies() []Technology {
	technologyCacheMutex.Lock()
	defer technologyCacheMutex.Unlock()
	if technologyCacheLoaded {
		return technologyCache
	}
	technologyCache = loadTechnologiesInternal()
	technologyCacheLoaded = true
	return technologyCache
}

func loadTechnologiesInternal() []Technology {
	inventory := codebase.NewCodebaseContext(rootDir)
	inventory.LoadBundles()
	var technologies []Technology
	for _, source := range inventory.Technologies {
		technology := Technology{Name: source.Name, Root: source.Root, Kind: TechnologyKind(source.Kind), Emoji: source.Emoji, Bundles: make([]Bundle, 0, len(source.Bundles))}
		for _, row := range source.Bundles {
			bundle := Bundle{Name: row.Name, Root: row.Root, SourceRoot: row.SourceRoot, TechnologyName: row.TechnologyName, Tags: row.Tags, Kind: BundleKind(row.Kind), Emoji: row.Emoji}
			for _, pkg := range row.Packages {
				bundle.Packages = append(bundle.Packages, Package(pkg))
			}
			technology.Bundles = append(technology.Bundles, bundle)
		}
		technologies = append(technologies, technology)
	}
	return technologies
}

// ◼LoadCheckpoints MUST return all matching checkpoints from the data source.
// 🔢️LoadCheckpoints loads and returns checkpoints from the data source.
func LoadCheckpoints(limit *int) []Checkpoint {
	args := []string{"log", "--pretty=format:%H|%aN|%ad|%s", "--date=iso-strict"}
	if limit != nil {
		args = append(args, fmt.Sprintf("-n%d", *limit))
	}

	cmd := workspace.ToolCommand("git", args...)
	cmd.Dir = rootDir
	out, err := cmd.Output()
	if err != nil {
		return []Checkpoint{}
	}
	lines := strings.Split(string(out), "\n")
	var checkpoints []Checkpoint
	for _, line := range lines {
		parts := strings.Split(line, "|")
		if len(parts) >= 4 {
			sha := parts[0]

			dateStr := parts[2]
			title := strings.Join(parts[3:], "|")
			date, _ := time.Parse(time.RFC3339, dateStr)

			checkpoints = append(checkpoints, Checkpoint{
				ID:    sha,
				SHA:   sha,
				Title: title,
				Date:  date,
			})
		}
	}
	return checkpoints
}

// 📦️LoadBundles MUST return all matching bundles from the data source.
// 🗄️LoadBundles loads and returns bundles from the data source.
func LoadBundles() []Bundle {
	return bundlesOf(LoadTechnologies())
}

func bundlesOf(technologies []Technology) []Bundle {
	var bundles []Bundle
	for _, p := range technologies {
		bundles = append(bundles, p.Bundles...)
	}
	return bundles
}

// 📨️GetTechnologies MUST retrieve the requested value or return an error.
// 🔺️GetTechnologies retrieves and returns the technologies.
func GetTechnologies() []Bundle {
	return LoadBundles()
}

// 🔵️StreamBundles MUST invoke the callback for each matching bundles entry.
// 🎯️StreamBundles streams bundles entries through the callback.
func StreamBundles(ctx context.Context, out chan<- Bundle, opts ...StreamOptions) error {
	defer close(out)
	var options StreamOptions
	if len(opts) > 0 {
		options = opts[0]
	}

	bundles := LoadBundles()
	for _, b := range bundles {
		if !matchesFilter(b.Name, options) {
			continue
		}
		queryMatches, queryErr := matchesQuery(ctx, b.Name+" "+string(b.Kind), options)
		if queryErr != nil {
			return queryErr
		}
		if !queryMatches {
			continue
		}

		if !shouldIncludeBundleKind(b.Kind, options) {
			continue
		}

		if !bundleMatchesKinds(b, options) {
			continue
		}

		select {
		case <-ctx.Done():
			return ctx.Err()
		default:
			out <- b
		}
	}
	return nil
}

// 🔴️bundleMatchesKinds holds the data fields for a bundleMatchesKinds record.
func bundleMatchesKinds(b Bundle, opts StreamOptions) bool {
	if len(opts.IncludeKinds) == 0 && len(opts.ExcludeKinds) == 0 {
		return true
	}

	bundleRoot := filepath.Join(rootDir, b.Root)
	hasIncluded := false
	hasExcluded := false

	if len(opts.IncludeKinds) == 0 {
		hasIncluded = true
	}

	filepath.Walk(bundleRoot, func(path string, info os.FileInfo, err error) error {
		if err != nil || info.IsDir() {
			return nil
		}
		if isRepoExcludedPath(path) || isGitIgnored(path) {
			return nil
		}

		kind := DeriveFileKind(filepath.Base(path))

		if len(opts.IncludeKinds) > 0 {
			for _, k := range opts.IncludeKinds {
				if k == kind {
					hasIncluded = true
				}
			}
		}

		for _, k := range opts.ExcludeKinds {
			if k == kind {
				hasExcluded = true
			}
		}

		if hasIncluded && (len(opts.ExcludeKinds) == 0 || hasExcluded) {
			return filepath.SkipAll
		}
		return nil
	})

	if len(opts.IncludeKinds) > 0 && !hasIncluded {
		return false
	}

	if len(opts.ExcludeKinds) > 0 && hasExcluded {
		return false
	}

	return true
}

// 🟡️StreamTechnologies MUST invoke the callback for each matching technologies entry.
// 🔻️StreamTechnologies streams technologies entries through the callback.
func StreamTechnologies(ctx context.Context, out chan<- Technology, opts ...StreamOptions) error {
	defer close(out)
	var options StreamOptions
	if len(opts) > 0 {
		options = opts[0]
	}

	technologies := LoadTechnologies()
	for _, p := range technologies {
		if !matchesFilter(p.Name, options) {
			continue
		}
		queryMatches, queryErr := matchesQuery(ctx, p.Name+" "+string(p.Kind), options)
		if queryErr != nil {
			return queryErr
		}
		if !queryMatches {
			continue
		}
		select {
		case <-ctx.Done():
			return ctx.Err()
		default:
			out <- p
		}
	}
	return nil
}

// 🟢️runTechnologyList holds the data fields for a runTechnologyList record.
func runTechnologyList(factory EngineFactory, config Config, cmd *command.Command, args []string) error {
	opts := getStreamOptions(cmd)
	stream := make(chan Event)
	go func() {
		defer close(stream)
		stream <- Event{Kind: KindStart, Command: "technology list"}

		projChan := make(chan Technology)
		go func() {
			StreamTechnologies(context.Background(), projChan, opts)
		}()

		for p := range projChan {
			data, err := json.Marshal(map[string]interface{}{"technology": p})
			if err != nil {
				continue
			}
			stream <- Event{Kind: KindResult, Command: "technology list", Data: data}
		}
		stream <- Event{Kind: KindDone, Done: &DonePayload{ExitCode: 0, Status: "ok"}}
	}()

	return renderStream(cmd, &config, stream)
}

// 🌳️runTechnologyTree holds the data fields for a runTechnologyTree record.
func runTechnologyTree(factory EngineFactory, config Config, cmd *command.Command, args []string) error {
	opts := getStreamOptions(cmd)
	stream := make(chan Event)
	go func() {
		defer close(stream)
		stream <- Event{Kind: KindStart, Command: "technology tree"}

		projChan := make(chan Technology)
		go func() {
			StreamTechnologies(context.Background(), projChan, opts)
		}()

		var technologies []Technology
		for p := range projChan {
			technologies = append(technologies, p)
		}
		var events []Event
		for _, p := range technologies {
			data, err := json.Marshal(map[string]interface{}{"technology": p})
			if err != nil {
				continue
			}
			events = append(events, Event{Kind: KindResult, Command: "technology tree", Data: data})
		}
		sort.Slice(events, func(i, j int) bool {
			return formatMarkdownResult(events[i].Command, events[i].Data) < formatMarkdownResult(events[j].Command, events[j].Data)
		})
		for _, ev := range events {
			stream <- ev
		}
		stream <- Event{Kind: KindDone, Done: &DonePayload{ExitCode: 0, Status: "ok"}}
	}()

	return renderStream(cmd, &config, stream)
}
