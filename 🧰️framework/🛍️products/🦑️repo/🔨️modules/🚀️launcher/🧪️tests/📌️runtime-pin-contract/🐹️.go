// 📌️ Go subject of the runtime pin: the Go launcher selects the pinned archive, finds the verified install and names the user cache of its own host as the TypeScript guard does.
// @see ./🟦️.ts
// @see ./🐍️.py
package adapter

import (
	"encoding/json"
	"fmt"
	"os"
	"path/filepath"
	"runtime"
	"strings"

	launcher "github.com/usalu/semio/repo/launcher"
	host "semio.tech/repo/test"
)

// region 🔖️Fixture

const pinFixture = "shared://📌️runtime-pin-contract/🔣️.json"

type pinStore struct{ Store, Executable, Receipt string }

type pinFixtureDocument struct {
	Registry launcher.Registry
	Select   []struct {
		ID, Platform, Arch string
		Musl               bool
		Archive            *string
	}
	Locate []struct {
		ID, Platform, Arch string
		Musl               bool
		Stores             []pinStore
		Origin             *string
	}
	Cache []struct {
		ID, Platform string
		Environment  map[string]string
		Home         string
		Directory    *string
	}
}

func loadPinFixture(ctx *host.Context) (pinFixtureDocument, error) {
	var fixture pinFixtureDocument
	raw, err := ctx.InputBytes(pinFixture)
	if err != nil {
		return fixture, err
	}
	return fixture, json.Unmarshal(raw, &fixture)
}

func hostPlatformName() string {
	if runtime.GOOS == "windows" {
		return "win32"
	}
	return runtime.GOOS
}

func pinRequest(fixture *pinFixtureDocument, root, platform, arch string, musl bool, values map[string]string) launcher.ProvisionRequest {
	return launcher.ProvisionRequest{Root: root, Name: "bun", Registry: &fixture.Registry, Runtime: fixture.Registry.Runtimes["bun"], Platform: platform, Arch: arch, Musl: musl, Env: func(name string) string { return values[name] }}
}

// endregion 🔖️Fixture

// region 🔖️Scenarios

func pinnedArchivePerHost(ctx *host.Context) (host.Outcome, error) {
	fixture, err := loadPinFixture(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	rows := make([]map[string]any, 0, len(fixture.Select))
	for _, row := range fixture.Select {
		runtimeRow := fixture.Registry.Runtimes["bun"]
		got, ok := (&runtimeRow).Distribution(row.Platform, row.Arch, row.Musl)
		if row.Archive == nil && ok || row.Archive != nil && (!ok || got.Archive != *row.Archive) {
			return host.Outcome{}, fmt.Errorf("%s: got %+v %v", row.ID, got, ok)
		}
		var archive any
		if ok {
			archive = got.Archive
		}
		rows = append(rows, map[string]any{"id": row.ID, "archive": archive})
	}
	return host.Outcome{Projection: map[string]any{"rows": rows}}, nil
}

func writePinStore(directory, name, sha string, store pinStore) error {
	if err := os.MkdirAll(directory, 0o755); err != nil {
		return err
	}
	if store.Executable != "absent" {
		mode := os.FileMode(0o644)
		if store.Executable == "present" {
			mode = 0o755
		}
		if err := os.WriteFile(filepath.Join(directory, name), []byte("12345"), mode); err != nil {
			return err
		}
	}
	if store.Receipt == "absent" {
		return nil
	}
	receipt := map[string]any{"archive": strings.Repeat("0", 64)}
	if store.Receipt == "ok" || store.Receipt == "size-mismatch" || store.Receipt == "ok-sized" {
		receipt["archive"] = sha
	}
	if store.Receipt == "size-mismatch" {
		receipt["bytes"] = 99
	}
	if store.Receipt == "ok-sized" {
		receipt["bytes"] = 5
	}
	raw, _ := json.Marshal(receipt)
	return os.WriteFile(filepath.Join(directory, ".toolchain.json"), raw, 0o644)
}

func hostInstallLocation(ctx *host.Context) (host.Outcome, error) {
	fixture, err := loadPinFixture(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	rows := []map[string]any{}
	for _, row := range fixture.Locate {
		if row.Platform != hostPlatformName() {
			continue
		}
		root, err := os.MkdirTemp(ctx.WorkDir, "pin-")
		if err != nil {
			return host.Outcome{}, err
		}
		defer os.RemoveAll(root)
		request := pinRequest(&fixture, root, row.Platform, row.Arch, row.Musl, map[string]string{fixture.Registry.Cache.Environment: filepath.Join(root, "cache")})
		runtimeRow := request.Runtime
		distribution, supported := (&runtimeRow).Distribution(row.Platform, row.Arch, row.Musl)
		var origin any
		if supported {
			tools, user, err := request.StoreDirectories(distribution)
			if err != nil {
				return host.Outcome{}, err
			}
			places := map[string]string{"tools": tools, "user": user}
			for _, store := range row.Stores {
				if err := writePinStore(places[store.Store], request.Runtime.ExecutableName(), distribution.Sha256, store); err != nil {
					return host.Outcome{}, err
				}
			}
			install, found, err := request.Locate()
			if err != nil {
				return host.Outcome{}, fmt.Errorf("%s: %w", row.ID, err)
			}
			if found {
				origin = install.Origin
			}
		}
		if (row.Origin == nil) != (origin == nil) || row.Origin != nil && origin != *row.Origin {
			return host.Outcome{}, fmt.Errorf("%s: got %v want %v", row.ID, origin, row.Origin)
		}
		rows = append(rows, map[string]any{"id": row.ID, "origin": origin})
	}
	return host.Outcome{Projection: map[string]any{"rows": rows}}, nil
}

func hostUserCacheDirectory(ctx *host.Context) (host.Outcome, error) {
	fixture, err := loadPinFixture(ctx)
	if err != nil {
		return host.Outcome{}, err
	}
	names := []string{"HOME", "XDG_CACHE_HOME", "LocalAppData"}
	saved := map[string]string{}
	for _, name := range names {
		saved[name] = os.Getenv(name)
	}
	defer func() {
		for name, value := range saved {
			os.Setenv(name, value)
		}
	}()
	rows := []map[string]any{}
	for _, row := range fixture.Cache {
		if row.Platform != hostPlatformName() {
			continue
		}
		os.Setenv("HOME", row.Home)
		os.Setenv("XDG_CACHE_HOME", row.Environment["XDG_CACHE_HOME"])
		os.Setenv("LocalAppData", row.Environment["LocalAppData"])
		runtimeRow := fixture.Registry.Runtimes["bun"]
		distribution := runtimeRow.Distributions[0]
		for _, candidate := range runtimeRow.Distributions {
			if candidate.Platform == row.Platform {
				distribution = candidate
			}
		}
		_, user, failure := pinRequest(&fixture, ctx.WorkDir, row.Platform, distribution.Arch, false, nil).StoreDirectories(distribution)
		var directory any
		if row.Directory == nil {
			if failure == nil {
				return host.Outcome{}, fmt.Errorf("%s: got %q, want a refusal", row.ID, user)
			}
		} else {
			want := filepath.Join(append(append([]string{*row.Directory}, fixture.Registry.Cache.User...), "bun", distribution.Sha256)...)
			if failure != nil || user != want {
				return host.Outcome{}, fmt.Errorf("%s: got %q %v want %q", row.ID, user, failure, want)
			}
			suffix := string(filepath.Separator) + filepath.Join(append(append([]string{}, fixture.Registry.Cache.User...), "bun", distribution.Sha256)...)
			directory = strings.TrimSuffix(user, suffix)
		}
		rows = append(rows, map[string]any{"id": row.ID, "directory": directory})
	}
	return host.Outcome{Projection: map[string]any{"rows": rows}}, nil
}

// endregion 🔖️Scenarios

// region 🔖️Registration

// 🌉️Adapter is the registration entry point the generated host calls.
func Adapter() *host.Adapter {
	return host.NewAdapter("go").
		Subject("pinned-archive-per-host", pinnedArchivePerHost).
		Subject("host-install-location", hostInstallLocation).
		Subject("host-user-cache-directory", hostUserCacheDirectory)
}

// endregion 🔖️Registration
